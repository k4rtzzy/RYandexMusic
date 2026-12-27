package com.ryandexmusic.app.data

import okhttp3.OkHttpClient
import okhttp3.Request
import org.json.JSONArray
import org.json.JSONObject
import java.net.URLEncoder
import java.nio.charset.StandardCharsets
import java.util.concurrent.TimeUnit
import kotlin.math.abs

object LyricsApi {
    private val http = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(10, TimeUnit.SECONDS)
        .build()

    private const val USER_AGENT = "RYandexNative/0.5.2 (Android)"

    fun parseLrc(raw: String): List<LyricLine> {
        val result = ArrayList<LyricLine>()
        for (rawLine in raw.lineSequence()) {
            var rest = rawLine.trim()
            val timestamps = ArrayList<Long>()

            while (rest.startsWith("[")) {
                val closeIdx = rest.indexOf(']')
                if (closeIdx <= 0) break
                val tag = rest.substring(1, closeIdx)
                val ms = parseTimestamp(tag)
                if (ms != null) {
                    timestamps.add(ms)
                    rest = rest.substring(closeIdx + 1)
                } else {
                    timestamps.clear()
                    break
                }
            }

            val text = rest.trim()
            if (text.isEmpty() || timestamps.isEmpty()) continue
            for (t in timestamps) {
                result.add(LyricLine(t, text))
            }
        }
        result.sortBy { it.timeMs }
        return result
    }

    private fun parseTimestamp(tag: String): Long? {
        val colon = tag.indexOf(':')
        if (colon <= 0) return null
        val mins = tag.substring(0, colon).trim().toLongOrNull() ?: return null
        val secPart = tag.substring(colon + 1)
        val dot = secPart.indexOf('.')
        val secs: Long
        val fracMs: Long
        if (dot >= 0) {
            secs = secPart.substring(0, dot).trim().toLongOrNull() ?: return null
            val frac = secPart.substring(dot + 1).trim()
            fracMs = when (frac.length) {
                0 -> 0L
                1 -> (frac.toLongOrNull() ?: return null) * 100L
                2 -> (frac.toLongOrNull() ?: return null) * 10L
                3 -> frac.toLongOrNull() ?: return null
                else -> frac.substring(0, 3).toLongOrNull() ?: return null
            }
        } else {
            secs = secPart.trim().toLongOrNull() ?: return null
            fracMs = 0L
        }
        return mins * 60_000L + secs * 1_000L + fracMs
    }

    fun plainToLines(raw: String): List<LyricLine> {
        return raw.lineSequence()
            .map { it.trim() }
            .filter { it.isNotEmpty() }
            .map { LyricLine(0L, it) }
            .toList()
    }

    fun activeLineIndex(lines: List<LyricLine>, elapsedMs: Long): Int? {
        if (lines.isEmpty()) return null
        var active: Int? = null
        for (i in lines.indices) {
            if (lines[i].timeMs <= elapsedMs) {
                active = i
            } else {
                break
            }
        }
        return active
    }

    fun fetchLrclib(artist: String, title: String, durationMs: Long): LyricsData? {
        val durSec = (durationMs / 1000L).coerceAtLeast(1L)
        val primaryArtist = artist.substringBefore(',').trim()

        // 1. Exact lookup
        val exactUrl = "https://lrclib.net/api/get?artist_name=${enc(primaryArtist)}&track_name=${enc(title)}&duration=$durSec"
        runCatching {
            val req = Request.Builder().url(exactUrl).header("User-Agent", USER_AGENT).build()
            http.newCall(req).execute().use { resp ->
                if (resp.isSuccessful) {
                    val body = resp.body?.string() ?: return@use
                    extractEntry(JSONObject(body), "LRCLIB")?.let { return it }
                }
            }
        }

        // 2. Fuzzy search fallback
        val searchUrl = "https://lrclib.net/api/search?q=${enc("$primaryArtist $title")}"
        runCatching {
            val req = Request.Builder().url(searchUrl).header("User-Agent", USER_AGENT).build()
            http.newCall(req).execute().use { resp ->
                if (resp.isSuccessful) {
                    val body = resp.body?.string() ?: return@use
                    val arr = JSONArray(body)
                    var bestSynced: Pair<Long, LyricsData>? = null
                    var bestPlain: LyricsData? = null
                    for (i in 0 until arr.length()) {
                        val item = arr.optJSONObject(i) ?: continue
                        val data = extractEntry(item, "LRCLIB • поиск") ?: continue
                        val itemDur = item.optDouble("duration", durSec.toDouble()).toLong()
                        val diff = abs(itemDur - durSec)
                        if (data.synced) {
                            if (bestSynced == null || diff < bestSynced.first) {
                                bestSynced = diff to data
                            }
                        } else if (bestPlain == null) {
                            bestPlain = data
                        }
                    }
                    return bestSynced?.second ?: bestPlain
                }
            }
        }

        return null
    }

    private fun extractEntry(obj: JSONObject, source: String): LyricsData? {
        val syncedRaw = obj.optString("syncedLyrics", "").takeIf { it.isNotBlank() && it != "null" }
        if (syncedRaw != null) {
            val lines = parseLrc(syncedRaw)
            if (lines.isNotEmpty()) {
                return LyricsData(lines, synced = true, source = "$source • синхр.")
            }
        }
        val plainRaw = obj.optString("plainLyrics", "").takeIf { it.isNotBlank() && it != "null" }
        if (plainRaw != null) {
            val lines = plainToLines(plainRaw)
            if (lines.isNotEmpty()) {
                return LyricsData(lines, synced = false, source = "$source • текст")
            }
        }
        return null
    }

    private fun enc(value: String): String =
        URLEncoder.encode(value, StandardCharsets.UTF_8.name())
}
