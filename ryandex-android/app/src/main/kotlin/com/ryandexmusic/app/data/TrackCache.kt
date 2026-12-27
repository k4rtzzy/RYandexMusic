package com.ryandexmusic.app.data

import android.content.Context
import java.io.File

class TrackCache(
    private val dir: File,
    private val maxBytes: Long = DEFAULT_MAX_BYTES
) {
    constructor(context: Context) : this(File(context.cacheDir, "track_cache"))

    private fun fileFor(trackId: String): File {
        val safe = trackId.filter { it.isLetterOrDigit() || it == '-' || it == '_' }
        return File(dir, "$safe.audio")
    }

    fun getFile(trackId: String): File? {
        val file = fileFor(trackId)
        if (!file.exists() || !file.isFile || file.length() <= 0L) return null
        runCatching { file.setLastModified(System.currentTimeMillis()) }
        return file
    }

    fun put(trackId: String, bytes: ByteArray): File? {
        return runCatching {
            if (!dir.exists()) dir.mkdirs()
            val file = fileFor(trackId)
            val tmp = File(dir, "${file.name}.tmp")
            tmp.writeBytes(bytes)
            if (file.exists()) file.delete()
            tmp.renameTo(file)
            evictIfNeeded()
            file
        }.getOrNull()
    }

    fun totalBytes(): Long {
        val files = dir.listFiles() ?: return 0L
        return files.filter { it.isFile && it.name.endsWith(".audio") }.sumOf { it.length() }
    }

    fun fileCount(): Int {
        val files = dir.listFiles() ?: return 0
        return files.count { it.isFile && it.name.endsWith(".audio") }
    }

    fun clear() {
        val files = dir.listFiles() ?: return
        for (f in files) {
            runCatching { f.delete() }
        }
    }

    private fun evictIfNeeded() {
        val files = dir.listFiles()
            ?.filter { it.isFile && it.name.endsWith(".audio") }
            ?.toMutableList() ?: return

        var total = files.sumOf { it.length() }
        if (total <= maxBytes) return

        files.sortBy { it.lastModified() }
        for (file in files) {
            if (total <= maxBytes) break
            val size = file.length()
            if (file.delete()) {
                total = (total - size).coerceAtLeast(0L)
            }
        }
    }

    companion object {
        const val DEFAULT_MAX_BYTES: Long = 500L * 1024L * 1024L
    }
}
