package com.ryandexmusic.app.data

import okhttp3.OkHttpClient
import okhttp3.Request
import org.json.JSONObject
import java.util.concurrent.TimeUnit

object Updater {
    const val LATEST_RELEASE_API = "https://api.github.com/repos/k4rtzzy/RYandexMusic/releases/latest"
    const val RELEASES_PAGE_URL = "https://github.com/k4rtzzy/RYandexMusic/releases/latest"

    private val http = OkHttpClient.Builder()
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(10, TimeUnit.SECONDS)
        .build()

    fun checkLatestRelease(currentVersion: String): UpdateCheckResult {
        return try {
            val req = Request.Builder()
                .url(LATEST_RELEASE_API)
                .header("User-Agent", "RYandexMusic-Android")
                .build()
            http.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) {
                    return UpdateCheckResult.Error("HTTP ${resp.code}")
                }
                val body = JSONObject(resp.body?.string().orEmpty())
                val tag = body.optString("tag_name", "")
                val url = body.optString("html_url", RELEASES_PAGE_URL).ifBlank { RELEASES_PAGE_URL }
                if (tag.isEmpty()) return UpdateCheckResult.Error("Пустой tag_name")
                val remote = tag.removePrefix("v")
                val local = currentVersion.removePrefix("v")
                if (isNewerSemver(remote, local)) {
                    UpdateCheckResult.UpdateAvailable(tag = tag, url = url)
                } else {
                    UpdateCheckResult.UpToDate(tag)
                }
            }
        } catch (_: Exception) {
            UpdateCheckResult.Error("Нет связи с GitHub")
        }
    }

    fun isNewerSemver(remote: String, local: String): Boolean {
        val r = remote.split('.').map { it.toIntOrNull() ?: 0 }
        val l = local.split('.').map { it.toIntOrNull() ?: 0 }
        for (i in 0 until 3) {
            val rv = r.getOrElse(i) { 0 }
            val lv = l.getOrElse(i) { 0 }
            if (rv != lv) return rv > lv
        }
        return false
    }
}
