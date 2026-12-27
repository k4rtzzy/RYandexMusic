package com.ryandexmusic.app.data

import okhttp3.FormBody
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONArray
import org.json.JSONObject
import java.net.URLEncoder
import java.nio.charset.StandardCharsets
import java.security.MessageDigest
import java.util.concurrent.TimeUnit

class YandexMusicApi(rawToken: String) {
    val token: String = extractTokenFromInput(rawToken)

    private val http = OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(25, TimeUnit.SECONDS)
        .writeTimeout(15, TimeUnit.SECONDS)
        .build()

    init {
        require(token.isNotEmpty()) { "Токен пустой" }
    }

    private fun newRequest(url: String): Request.Builder = Request.Builder()
        .url(url)
        .header("Authorization", "OAuth $token")
        .header("User-Agent", "RYandexNative/0.5.2 (Android)")
        .header("X-Yandex-Music-Client", CLIENT_HEADER)

    private fun getJson(path: String): JSONObject {
        val req = newRequest("$API_BASE$path").get().build()
        http.newCall(req).execute().use { resp ->
            val raw = resp.body?.string().orEmpty()
            val body = runCatching { JSONObject(raw) }.getOrElse {
                throw IllegalStateException("Ошибка JSON (HTTP ${resp.code})")
            }
            if (!resp.isSuccessful) {
                val msg = body.optJSONObject("error")?.optString("message").orEmpty().ifBlank { "ошибка API" }
                throw IllegalStateException("HTTP ${resp.code}: $msg")
            }
            return body
        }
    }

    fun accountStatus(): AccountInfo {
        val body = getJson("/account/status")
        val account = body.optJSONObject("result")?.optJSONObject("account")
            ?: throw IllegalStateException("Не найден раздел account в ответе")
        val uid = account.optLong("uid", -1L)
        if (uid <= 0L) throw IllegalStateException("Не удалось определить uid аккаунта")
        val login = account.optString("login", "user").ifBlank { "user" }
        val displayName = account.optString("displayName", "")
            .ifBlank { account.optString("fullName", "") }
            .ifBlank { login }
        val hasPlus = body.optJSONObject("result")?.optJSONObject("plus")?.optBoolean("hasPlus", false) ?: false
        return AccountInfo(uid = uid, login = login, displayName = displayName, hasPlus = hasPlus)
    }

    fun searchAll(query: String): SearchResults {
        val q = query.trim()
        if (q.isEmpty()) return SearchResults()
        val encoded = URLEncoder.encode(q, StandardCharsets.UTF_8.name())
        val body = getJson("/search?type=all&text=$encoded&page=0&nocorrect=false")
        val result = body.optJSONObject("result") ?: return SearchResults()

        val tracksArr = result.optJSONObject("tracks")?.optJSONArray("results")
        val tracks = parseTracksArray(tracksArr)

        val artists = ArrayList<ArtistItem>()
        val artistsArr = result.optJSONObject("artists")?.optJSONArray("results")
        if (artistsArr != null) {
            for (i in 0 until minOf(artistsArr.length(), 8)) {
                val v = artistsArr.optJSONObject(i) ?: continue
                val id = v.opt("id")?.toString()?.takeIf { it.isNotBlank() } ?: continue
                val name = v.optString("name", "").takeIf { it.isNotBlank() } ?: continue
                artists.add(ArtistItem(id, name))
            }
        }

        val albums = ArrayList<AlbumItem>()
        val albumsArr = result.optJSONObject("albums")?.optJSONArray("results")
        if (albumsArr != null) {
            for (i in 0 until minOf(albumsArr.length(), 8)) {
                val v = albumsArr.optJSONObject(i) ?: continue
                val id = v.opt("id")?.toString()?.takeIf { it.isNotBlank() } ?: continue
                val title = v.optString("title", "").takeIf { it.isNotBlank() } ?: continue
                val albumArtists = parseArtistsNames(v.optJSONArray("artists"))
                val year = if (v.has("year") && !v.isNull("year")) v.optLong("year") else null
                albums.add(AlbumItem(id, title, albumArtists, year))
            }
        }

        return SearchResults(tracks = tracks, artists = artists, albums = albums)
    }

    fun artistTracks(artistId: String): List<TrackItem> {
        val body = getJson("/artists/$artistId/tracks?page=0&page-size=50")
        return parseTracksArray(body.optJSONObject("result")?.optJSONArray("tracks"))
    }

    fun albumTracks(albumId: String): List<TrackItem> {
        val body = getJson("/albums/$albumId/with-tracks")
        val volumes = body.optJSONObject("result")?.optJSONArray("volumes") ?: return emptyList()
        val out = ArrayList<TrackItem>()
        for (i in 0 until volumes.length()) {
            val vol = volumes.optJSONArray(i) ?: continue
            out.addAll(parseTracksArray(vol))
        }
        return out
    }

    fun likedTrackIds(uid: Long): List<String> {
        val body = getJson("/users/$uid/likes/tracks")
        val arr = body.optJSONObject("result")?.optJSONObject("library")?.optJSONArray("tracks")
            ?: return emptyList()
        val out = ArrayList<String>(arr.length())
        for (i in 0 until arr.length()) {
            val item = arr.optJSONObject(i) ?: continue
            val id = item.opt("id")?.toString()?.takeIf { it.isNotBlank() } ?: continue
            out.add(id)
        }
        return out
    }

    fun likedTracks(uid: Long): List<TrackItem> {
        val ids = likedTrackIds(uid)
        if (ids.isEmpty()) return emptyList()
        return fetchTracksByIds(ids)
    }

    fun fetchTracksByIds(ids: List<String>): List<TrackItem> {
        val out = ArrayList<TrackItem>(ids.size)
        for (chunk in ids.chunked(200)) {
            val form = FormBody.Builder().add("track-ids", chunk.joinToString(",")).build()
            val req = newRequest("$API_BASE/tracks").post(form).build()
            http.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code} при загрузке треков")
                val body = JSONObject(resp.body?.string().orEmpty())
                out.addAll(parseTracksArray(body.optJSONArray("result")))
            }
        }
        return out
    }

    fun userPlaylists(uid: Long): List<PlaylistSummary> {
        val body = getJson("/users/$uid/playlists/list")
        val arr = body.optJSONArray("result") ?: return emptyList()
        val out = ArrayList<PlaylistSummary>(arr.length())
        for (i in 0 until arr.length()) {
            val item = arr.optJSONObject(i) ?: continue
            val kind = item.optLong("kind", -1L)
            if (kind < 0L) continue
            val title = item.optString("title", "").takeIf { it.isNotBlank() } ?: continue
            val count = item.optLong("trackCount", 0L)
            out.add(PlaylistSummary(kind = kind, title = title, trackCount = count))
        }
        return out
    }

    fun playlistTracks(uid: Long, kind: Long): List<TrackItem> {
        val body = getJson("/users/$uid/playlists/$kind")
        val arr = body.optJSONObject("result")?.optJSONArray("tracks") ?: return emptyList()
        val out = ArrayList<TrackItem>(arr.length())
        for (i in 0 until arr.length()) {
            val trackObj = arr.optJSONObject(i)?.optJSONObject("track") ?: continue
            parseTrack(trackObj)?.let { out.add(it) }
        }
        return out
    }

    fun setLike(uid: Long, trackId: String, like: Boolean) {
        val action = if (like) "add-multiple" else "remove"
        val form = FormBody.Builder().add("track-ids", trackId).build()
        val req = newRequest("$API_BASE/users/$uid/likes/tracks/$action").post(form).build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code} при изменении лайка")
        }
    }

    fun createPlaylist(uid: Long, title: String): PlaylistSummary {
        val form = FormBody.Builder()
            .add("title", title)
            .add("visibility", "private")
            .build()
        val req = newRequest("$API_BASE/users/$uid/playlists/create").post(form).build()
        http.newCall(req).execute().use { resp ->
            val body = JSONObject(resp.body?.string().orEmpty())
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code} при создании плейлиста")
            val kind = body.optJSONObject("result")?.optLong("kind", -1L) ?: -1L
            if (kind < 0L) throw IllegalStateException("Не получен kind плейлиста")
            return PlaylistSummary(kind = kind, title = title, trackCount = 0L)
        }
    }

    fun deletePlaylist(uid: Long, kind: Long) {
        val empty = FormBody.Builder().build()
        val req = newRequest("$API_BASE/users/$uid/playlists/$kind/delete").post(empty).build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code} при удалении плейлиста")
        }
    }

    fun addTrackToPlaylist(uid: Long, kind: Long, trackId: String, albumId: String?) {
        val meta = getJson("/users/$uid/playlists/$kind")
        val revision = meta.optJSONObject("result")?.optLong("revision", 1L) ?: 1L
        val diff = JSONArray().put(
            JSONObject()
                .put("op", "insert")
                .put("at", 0)
                .put(
                    "tracks",
                    JSONArray().put(
                        JSONObject()
                            .put("id", trackId)
                            .put("albumId", albumId.orEmpty())
                    )
                )
        )
        val form = FormBody.Builder()
            .add("diff", diff.toString())
            .add("revision", revision.toString())
            .build()
        val req = newRequest("$API_BASE/users/$uid/playlists/$kind/change-relative").post(form).build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code} при добавлении в плейлист")
        }
    }

    fun resolveAudioUrl(trackId: String): String {
        val body = getJson("/tracks/$trackId/download-info")
        val arr = body.optJSONArray("result")
            ?: throw IllegalStateException("Пустой список download-info")

        data class Candidate(val codec: String, val bitrate: Int, val infoUrl: String)

        val candidates = ArrayList<Candidate>()
        for (i in 0 until arr.length()) {
            val item = arr.optJSONObject(i) ?: continue
            val codec = item.optString("codec", "")
            if (codec != "mp3" && codec != "aac" && codec != "flac") continue
            val infoUrl = item.optString("downloadInfoUrl", "").takeIf { it.isNotBlank() } ?: continue
            val br = if (item.has("bitrateInKbps")) item.optInt("bitrateInKbps", 0) else item.optInt("bitrate_in_kbps", 0)
            candidates.add(Candidate(codec, br, infoUrl))
        }
        if (candidates.isEmpty()) {
            throw IllegalStateException("Нет незашифрованного аудиопотока (mp3/aac/flac)")
        }

        // Prefer highest bitrate MP3/AAC for broad Android ExoPlayer compatibility
        val best = candidates.maxWith(
            compareBy<Candidate>(
                {
                    when (it.codec) {
                        "mp3" -> 2
                        "flac" -> 1
                        else -> 0
                    }
                },
                { it.bitrate }
            )
        )

        val xmlReq = newRequest(best.infoUrl).get().build()
        val xml = http.newCall(xmlReq).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code} при чтении метаданных потока")
            resp.body?.string().orEmpty()
        }
        return buildSignedMediaUrl(xml)
    }

    fun downloadAudioBytes(url: String): ByteArray {
        val req = newRequest(url).get().build()
        http.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) throw IllegalStateException("HTTP ${resp.code} при загрузке аудио")
            return resp.body?.bytes() ?: throw IllegalStateException("Пустой аудиоответ")
        }
    }

    fun rotorDashboard(): List<WaveStation> {
        val body = getJson("/rotor/stations/dashboard")
        val arr = body.optJSONObject("result")?.optJSONArray("stations") ?: return emptyList()
        val seen = HashSet<String>()
        val out = ArrayList<WaveStation>()
        for (i in 0 until arr.length()) {
            val station = arr.optJSONObject(i)?.optJSONObject("station") ?: continue
            val idObj = station.optJSONObject("id") ?: continue
            val idType = idObj.optString("type", "").takeIf { it.isNotBlank() } ?: continue
            val tag = idObj.optString("tag", "").takeIf { it.isNotBlank() } ?: continue
            val name = station.optString("name", "").takeIf { it.isNotBlank() } ?: continue
            val key = "$idType:$tag"
            if (key == "user:onyourwave" || !seen.add(key)) continue
            val colorHex = station.optJSONObject("icon")?.optString("backgroundColor", "")?.takeIf { it.isNotBlank() }
            out.add(WaveStation(idType = idType, tag = tag, name = name, colorHex = colorHex))
        }
        return out
    }

    fun waveTracksForStation(stationId: String, lastTrackId: String?): WaveBatch {
        val path = if (lastTrackId != null) {
            "/rotor/station/$stationId/tracks?queue=$lastTrackId"
        } else {
            "/rotor/station/$stationId/tracks"
        }
        val body = getJson(path)
        val result = body.optJSONObject("result")
        val batchId = result?.optString("batchId", "").orEmpty()
        val seq = result?.optJSONArray("sequence") ?: return WaveBatch(batchId, emptyList())
        val seen = HashSet<String>()
        val tracks = ArrayList<TrackItem>(seq.length())
        for (i in 0 until seq.length()) {
            val tObj = seq.optJSONObject(i)?.optJSONObject("track") ?: continue
            val item = parseTrack(tObj) ?: continue
            if (seen.add(item.id)) {
                tracks.add(item)
            }
        }
        return WaveBatch(batchId = batchId, tracks = tracks)
    }

    fun waveFeedback(
        stationId: String,
        eventType: String,
        batchId: String,
        track: TrackItem? = null,
        totalPlayedSec: Float = 0f
    ) {
        runCatching {
            val url = "$API_BASE/rotor/station/$stationId/feedback?batch-id=$batchId"
            val ts = System.currentTimeMillis() / 1000L
            val payload = JSONObject()
                .put("type", eventType)
                .put("timestamp", ts)
            if (track != null) {
                val fullId = if (!track.albumId.isNullOrBlank()) "${track.id}:${track.albumId}" else track.id
                payload.put("trackId", fullId)
                payload.put("totalPlayedSeconds", totalPlayedSec.toDouble())
            }
            val body = payload.toString().toRequestBody("application/json".toMediaType())
            val req = newRequest(url).post(body).build()
            http.newCall(req).execute().close()
        }
    }

    fun yandexPlainLyrics(trackId: String): String? {
        return runCatching {
            val body = getJson("/tracks/$trackId/supplement")
            val full = body.optJSONObject("result")
                ?.optJSONObject("lyrics")
                ?.optString("fullLyrics", "")
                ?.trim()
            full?.takeIf { it.isNotEmpty() }
        }.getOrNull()
    }

    companion object {
        const val API_BASE = "https://api.music.yandex.net"
        private const val CLIENT_HEADER = "YandexMusicDesktopAppWindows/5.133.2"
        private const val DOWNLOAD_SALT = "XGRlBW9FXlekgbPrRHuSiA"
        const val OAUTH_URL =
            "https://oauth.yandex.ru/authorize?response_type=token&client_id=23cabbbdc6cd418abb4b39c32c41195d"
        private const val DEVICE_CLIENT_ID = "23cabbbdc6cd418abb4b39c32c41195d"
        private const val DEVICE_CLIENT_SECRET = "53bc75238f0c4d08a118e51fe9203300"

        private val authHttp = OkHttpClient.Builder()
            .connectTimeout(15, TimeUnit.SECONDS)
            .readTimeout(15, TimeUnit.SECONDS)
            .build()

        fun requestDeviceCode(): DeviceCodeSession {
            val form = FormBody.Builder().add("client_id", DEVICE_CLIENT_ID).build()
            val req = Request.Builder()
                .url("https://oauth.yandex.ru/device/code")
                .post(form)
                .build()
            authHttp.newCall(req).execute().use { resp ->
                val body = JSONObject(resp.body?.string().orEmpty())
                val deviceCode = body.optString("device_code", "").takeIf { it.isNotBlank() }
                    ?: throw IllegalStateException("Не получен device_code")
                val userCode = body.optString("user_code", "").takeIf { it.isNotBlank() }
                    ?: throw IllegalStateException("Не получен user_code")
                val verificationUrl = body.optString("verification_url", "https://ya.ru/device")
                    .ifBlank { "https://ya.ru/device" }
                val intervalSec = body.optLong("interval", 5L).coerceAtLeast(2L)
                return DeviceCodeSession(deviceCode, userCode, verificationUrl, intervalSec)
            }
        }

        fun pollDeviceToken(deviceCode: String): DevicePollResult {
            return try {
                val form = FormBody.Builder()
                    .add("grant_type", "device_code")
                    .add("code", deviceCode)
                    .add("client_id", DEVICE_CLIENT_ID)
                    .add("client_secret", DEVICE_CLIENT_SECRET)
                    .build()
                val req = Request.Builder()
                    .url("https://oauth.yandex.ru/token")
                    .post(form)
                    .build()
                authHttp.newCall(req).execute().use { resp ->
                    val raw = resp.body?.string().orEmpty()
                    val body = runCatching { JSONObject(raw) }.getOrNull() ?: return DevicePollResult.Pending
                    val tok = body.optString("access_token", "").takeIf { it.isNotBlank() }
                    if (tok != null) return DevicePollResult.Token(tok)
                    val err = body.optString("error", "").takeIf { it.isNotBlank() }
                    if (err != null) {
                        if (err == "authorization_pending" || err == "slow_down") {
                            return DevicePollResult.Pending
                        }
                        return DevicePollResult.Error(err)
                    }
                    DevicePollResult.Pending
                }
            } catch (e: Exception) {
                DevicePollResult.Error("Сеть: ${e.message ?: "ошибка"}")
            }
        }

        fun extractTokenFromInput(raw: String): String {
            val trimmed = raw.trim()
            val fragIdx = trimmed.indexOf('#')
            if (fragIdx >= 0) {
                val frag = trimmed.substring(fragIdx + 1)
                for (pair in frag.split('&')) {
                    if (pair.startsWith("access_token=")) {
                        val valStr = pair.removePrefix("access_token=")
                        if (valStr.isNotEmpty()) return valStr
                    }
                }
            }
            val qIdx = trimmed.indexOf('?')
            if (qIdx >= 0) {
                val query = trimmed.substring(qIdx + 1).substringBefore('#')
                for (pair in query.split('&')) {
                    if (pair.startsWith("access_token=")) {
                        val valStr = pair.removePrefix("access_token=")
                        if (valStr.isNotEmpty()) return valStr
                    }
                }
            }
            return trimmed
        }

        fun buildSignedMediaUrl(xml: String): String {
            val host = extractXmlTag(xml, "host") ?: throw IllegalStateException("XML: отсутствует <host>")
            val path = extractXmlTag(xml, "path") ?: throw IllegalStateException("XML: отсутствует <path>")
            val ts = extractXmlTag(xml, "ts") ?: throw IllegalStateException("XML: отсутствует <ts>")
            val s = extractXmlTag(xml, "s") ?: throw IllegalStateException("XML: отсутствует <s>")

            val pathTail = path.removePrefix("/")
            val md5 = MessageDigest.getInstance("MD5")
            md5.update(DOWNLOAD_SALT.toByteArray(StandardCharsets.UTF_8))
            md5.update(pathTail.toByteArray(StandardCharsets.UTF_8))
            md5.update(s.toByteArray(StandardCharsets.UTF_8))
            val sign = md5.digest().joinToString("") { "%02x".format(it) }
            return "https://$host/get-mp3/$sign/$ts$path"
        }

        private fun extractXmlTag(xml: String, tag: String): String? {
            val open = "<$tag>"
            val close = "</$tag>"
            val startIdx = xml.indexOf(open)
            if (startIdx < 0) return null
            val contentStart = startIdx + open.length
            val endIdx = xml.indexOf(close, contentStart)
            if (endIdx < 0) return null
            return xml.substring(contentStart, endIdx).trim()
        }

        private fun parseTracksArray(arr: JSONArray?): List<TrackItem> {
            if (arr == null) return emptyList()
            val out = ArrayList<TrackItem>(arr.length())
            for (i in 0 until arr.length()) {
                val obj = arr.optJSONObject(i) ?: continue
                parseTrack(obj)?.let { out.add(it) }
            }
            return out
        }

        private fun parseArtistsNames(arr: JSONArray?): String {
            if (arr == null) return ""
            val names = ArrayList<String>(arr.length())
            for (i in 0 until arr.length()) {
                val name = arr.optJSONObject(i)?.optString("name", "")?.takeIf { it.isNotBlank() }
                if (name != null) names.add(name)
            }
            return names.joinToString(", ")
        }

        private fun parseTrack(v: JSONObject): TrackItem? {
            val id = v.opt("id")?.toString()?.takeIf { it.isNotBlank() } ?: return null
            val title = v.optString("title", "").takeIf { it.isNotBlank() } ?: return null
            val artists = parseArtistsNames(v.optJSONArray("artists"))
            val firstAlbum = v.optJSONArray("albums")?.optJSONObject(0)
            val album = firstAlbum?.optString("title", "").orEmpty()
            val albumId = firstAlbum?.opt("id")?.toString()?.takeIf { it.isNotBlank() && it != "null" }
            val coverUri = v.optString("coverUri", "").takeIf { it.isNotBlank() && it != "null" }
                ?: firstAlbum?.optString("coverUri", "")?.takeIf { it.isNotBlank() && it != "null" }
            val durationMs = v.optLong("durationMs", 0L)
            val available = v.optBoolean("available", true)
            return TrackItem(
                id = id,
                title = title,
                artists = artists,
                album = album,
                albumId = albumId,
                coverUri = coverUri,
                durationMs = durationMs,
                available = available,
                localPath = null
            )
        }
    }
}
