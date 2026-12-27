package com.ryandexmusic.app.data

import kotlinx.serialization.Serializable

@Serializable
enum class RepeatMode {
    OFF,
    ALL,
    ONE
}

@Serializable
enum class AppTheme {
    GRAPHITE,
    OLED
}

@Serializable
data class HistoryEntry(
    val id: String,
    val title: String,
    val artists: String,
    val album: String = "",
    val albumId: String? = null,
    val coverUri: String? = null,
    val durationMs: Long = 0L,
    val localPath: String? = null
) {
    fun toTrackItem(): TrackItem = TrackItem(
        id = id,
        title = title,
        artists = artists,
        album = album,
        albumId = albumId,
        coverUri = coverUri,
        durationMs = durationMs,
        available = true,
        localPath = localPath
    )
}

@Serializable
data class NativeConfig(
    val token: String? = null,
    val volume: Float = 0.7f,
    val eqBands: List<Float> = List(10) { 0f },
    val eqEnabled: Boolean = false,
    val normalizeAudio: Boolean = false,
    val shuffle: Boolean = false,
    val repeatMode: RepeatMode = RepeatMode.OFF,
    val theme: AppTheme = AppTheme.GRAPHITE,
    val recentTracks: List<HistoryEntry> = emptyList()
)

data class DeviceCodeSession(
    val deviceCode: String,
    val userCode: String,
    val verificationUrl: String,
    val intervalSec: Long
)

sealed interface DevicePollResult {
    data object Pending : DevicePollResult
    data class Token(val accessToken: String) : DevicePollResult
    data class Error(val message: String) : DevicePollResult
}

data class AccountInfo(
    val uid: Long,
    val login: String,
    val displayName: String,
    val hasPlus: Boolean
)

data class TrackItem(
    val id: String,
    val title: String,
    val artists: String,
    val album: String = "",
    val albumId: String? = null,
    val coverUri: String? = null,
    val durationMs: Long = 0L,
    val available: Boolean = true,
    val localPath: String? = null
) {
    fun durationLabel(): String {
        val secs = (durationMs / 1000L).coerceAtLeast(0L)
        return "%d:%02d".format(secs / 60L, secs % 60L)
    }

    fun coverUrl(size: String = "400x400"): String? {
        val uri = coverUri ?: return null
        if (uri.startsWith("http://") || uri.startsWith("https://")) return uri
        return "https://${uri.replace("%%", size)}"
    }

    fun toHistoryEntry(): HistoryEntry = HistoryEntry(
        id = id,
        title = title,
        artists = artists,
        album = album,
        albumId = albumId,
        coverUri = coverUri,
        durationMs = durationMs,
        localPath = localPath
    )
}

data class WaveBatch(
    val batchId: String,
    val tracks: List<TrackItem>
)

data class WaveStation(
    val idType: String,
    val tag: String,
    val name: String,
    val colorHex: String? = null
) {
    fun stationId(): String = "$idType:$tag"
}

data class PlaylistSummary(
    val kind: Long,
    val title: String,
    val trackCount: Long
)

data class ArtistItem(
    val id: String,
    val name: String
)

data class AlbumItem(
    val id: String,
    val title: String,
    val artists: String,
    val year: Long? = null
)

data class SearchResults(
    val tracks: List<TrackItem> = emptyList(),
    val artists: List<ArtistItem> = emptyList(),
    val albums: List<AlbumItem> = emptyList()
)

data class LyricLine(
    val timeMs: Long,
    val text: String
)

data class LyricsData(
    val lines: List<LyricLine>,
    val synced: Boolean,
    val source: String
)

sealed interface UpdateCheckResult {
    data class UpToDate(val tag: String) : UpdateCheckResult
    data class UpdateAvailable(val tag: String, val url: String) : UpdateCheckResult
    data class Error(val message: String) : UpdateCheckResult
}

object EqPresets {
    val FREQS = floatArrayOf(32f, 64f, 125f, 250f, 500f, 1000f, 2000f, 4000f, 8000f, 16000f)
    val LABELS = listOf("32", "64", "125", "250", "500", "1k", "2k", "4k", "8k", "16k")

    val PRESETS: List<Pair<String, List<Float>>> = listOf(
        "Flat" to List(10) { 0f },
        "Bass" to listOf(6f, 5f, 4f, 2f, 0f, 0f, 0f, 0f, 1f, 1.5f),
        "Rock" to listOf(4f, 3f, 1f, -1f, -1.5f, 0.5f, 2.5f, 3.5f, 3f, 2.5f),
        "Electronic" to listOf(5f, 4f, 2f, 0f, -2f, 0f, 2f, 3.5f, 4.5f, 4f),
        "Vocal" to listOf(-2f, -1.5f, -0.5f, 1.5f, 3.5f, 4f, 3f, 1f, 0f, -1f),
        "Acoustic" to listOf(3f, 2.5f, 1f, 0.5f, 1f, 1f, 2f, 2.5f, 2f, 1.5f)
    )
}
