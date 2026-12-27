package com.ryandexmusic.app.ui

import android.app.Application
import android.content.ComponentName
import android.graphics.Bitmap
import android.graphics.drawable.BitmapDrawable
import android.net.Uri
import android.provider.OpenableColumns
import androidx.compose.ui.graphics.Color
import androidx.core.content.ContextCompat
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import coil.imageLoader
import coil.request.ImageRequest
import coil.request.SuccessResult
import com.ryandexmusic.app.BuildConfig
import com.ryandexmusic.app.RYandexApp
import com.ryandexmusic.app.data.*
import com.ryandexmusic.app.playback.AudioEffectsBridge
import com.ryandexmusic.app.playback.PlaybackService
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlin.math.pow
import kotlin.random.Random

enum class MainTab {
    WAVE,
    SEARCH,
    COLLECTION,
    LYRICS,
    ACCOUNT
}

enum class CollectionSection {
    LIKED,
    PLAYLISTS,
    HISTORY,
    QUEUE,
    PLAYLIST_DETAIL,
    ARTIST_DETAIL,
    ALBUM_DETAIL
}

data class MusicUiState(
    val config: NativeConfig = NativeConfig(),
    val account: AccountInfo? = null,
    val authBusy: Boolean = false,
    val deviceSession: DeviceCodeSession? = null,

    val activeTab: MainTab = MainTab.WAVE,
    val collectionSection: CollectionSection = CollectionSection.LIKED,
    val collectionDetailTitle: String = "",

    val searchQuery: String = "",
    val searchResults: SearchResults = SearchResults(),
    val searchLoading: Boolean = false,

    val likedTracks: List<TrackItem> = emptyList(),
    val likedIds: Set<String> = emptySet(),
    val playlists: List<PlaylistSummary> = emptyList(),
    val detailTracks: List<TrackItem> = emptyList(),
    val collectionLoading: Boolean = false,

    // My Wave (Rotor)
    val waveStationId: String = "user:onyourwave",
    val waveStationName: String = "Моя волна",
    val waveBatchId: String? = null,
    val waveStations: List<WaveStation> = emptyList(),
    val waveChips: List<StationChip> = Stations.buildRankedStationList("user:onyourwave", emptyList(), "", "", ""),
    val waveActive: Boolean = false,
    val waveLoading: Boolean = false,

    // Playback state
    val queue: List<TrackItem> = emptyList(),
    val currentIndex: Int = -1,
    val currentTrack: TrackItem? = null,
    val isPlaying: Boolean = false,
    val isBuffering: Boolean = false,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L,
    val ambientColor: Color = Color(0xFFFFCC00),

    // Lyrics
    val lyrics: LyricsData? = null,
    val lyricsLoading: Boolean = false,
    val lyricsTrackId: String? = null,

    // Sheets / dialogs
    val showNowPlaying: Boolean = false,
    val showEqSheet: Boolean = false,
    val trackForMenu: TrackItem? = null,

    // Settings / diagnostics
    val cacheBytes: Long = 0L,
    val cacheCount: Int = 0,
    val updateStatus: String? = null,
    val updateUrl: String? = null,
    val statusMessage: String? = null,
    val statusIsError: Boolean = false
)

class MusicViewModel(application: Application) : AndroidViewModel(application) {
    private val app = application as RYandexApp
    private val configStore = app.configStore
    private val trackCache = app.trackCache

    private val _state = MutableStateFlow(MusicUiState())
    val state: StateFlow<MusicUiState> = _state.asStateFlow()

    private var api: YandexMusicApi? = null
    private var mediaController: MediaController? = null
    private var pollDeviceJob: Job? = null
    private var positionJob: Job? = null
    private var currentTrackStartedAtMs: Long = 0L
    private var lastAutoAdvanceFromId: String? = null

    private val lyricsCache = HashMap<String, LyricsData?>()
    private val coverColorCache = HashMap<String, Color>()

    init {
        val cfg = configStore.load()
        _state.update {
            it.copy(
                config = cfg,
                cacheBytes = trackCache.totalBytes(),
                cacheCount = trackCache.fileCount()
            )
        }
        AudioEffectsBridge.update(cfg.eqEnabled, cfg.eqBands, cfg.normalizeAudio)
        connectMediaController()
        startPositionTicker()

        cfg.token?.takeIf { it.isNotBlank() }?.let { token ->
            loginWithToken(token, silent = true)
        }
    }

    private fun connectMediaController() {
        val token = SessionToken(app, ComponentName(app, PlaybackService::class.java))
        val future = MediaController.Builder(app, token).buildAsync()
        future.addListener({
            runCatching {
                val controller = future.get()
                mediaController = controller
                applyVolume(controller, _state.value.config.volume)
                controller.addListener(object : Player.Listener {
                    override fun onIsPlayingChanged(isPlaying: Boolean) {
                        _state.update { it.copy(isPlaying = isPlaying) }
                    }

                    override fun onPlaybackStateChanged(playbackState: Int) {
                        val buffering = playbackState == Player.STATE_BUFFERING
                        _state.update { it.copy(isBuffering = buffering) }
                        if (playbackState == Player.STATE_READY) {
                            val dur = controller.duration.takeIf { it > 0L } ?: (_state.value.currentTrack?.durationMs ?: 0L)
                            _state.update { it.copy(durationMs = dur) }
                        }
                        if (playbackState == Player.STATE_ENDED) {
                            val curId = _state.value.currentTrack?.id
                            if (curId != null && curId != lastAutoAdvanceFromId) {
                                lastAutoAdvanceFromId = curId
                                sendWaveFeedback("trackFinished", _state.value.currentTrack)
                                skipNext(userInitiated = false)
                            }
                        }
                    }

                    override fun onPlayerError(error: PlaybackException) {
                        showMessage("Ошибка воспроизведения: ${error.localizedMessage ?: error.errorCodeName}", isError = true)
                        _state.update { it.copy(isBuffering = false, isPlaying = false) }
                    }
                })
            }.onFailure {
                showMessage("Не удалось подключиться к аудиосервису", isError = true)
            }
        }, ContextCompat.getMainExecutor(app))
    }

    private fun startPositionTicker() {
        positionJob?.cancel()
        positionJob = viewModelScope.launch {
            while (isActive) {
                val ctrl = mediaController
                if (ctrl != null && _state.value.currentTrack != null) {
                    val pos = ctrl.currentPosition.coerceAtLeast(0L)
                    val dur = ctrl.duration.takeIf { it > 0L } ?: _state.value.durationMs
                    _state.update { it.copy(positionMs = pos, durationMs = dur) }
                }
                delay(250L)
            }
        }
    }

    private fun applyVolume(controller: MediaController?, sliderValue: Float) {
        val clamped = sliderValue.coerceIn(0f, 1f)
        // Perceptual volume curve matching desktop v^2.5
        val gain = clamped.pow(2.5f)
        controller?.volume = gain
    }

    fun showMessage(msg: String, isError: Boolean = false) {
        _state.update { it.copy(statusMessage = msg, statusIsError = isError) }
    }

    fun clearMessage() {
        _state.update { it.copy(statusMessage = null) }
    }

    fun setTab(tab: MainTab) {
        _state.update { it.copy(activeTab = tab) }
        if (tab == MainTab.LYRICS) {
            _state.value.currentTrack?.let { ensureLyricsLoaded(it) }
        } else if (tab == MainTab.COLLECTION && _state.value.likedTracks.isEmpty() && _state.value.account != null) {
            loadLikedTracks()
        }
    }

    fun setCollectionSection(section: CollectionSection, title: String = "") {
        _state.update { it.copy(collectionSection = section, collectionDetailTitle = title) }
        when (section) {
            CollectionSection.LIKED -> if (_state.value.likedTracks.isEmpty()) loadLikedTracks()
            CollectionSection.PLAYLISTS -> loadPlaylists()
            else -> Unit
        }
    }

    fun setShowNowPlaying(show: Boolean) {
        _state.update { it.copy(showNowPlaying = show) }
    }

    fun setShowEqSheet(show: Boolean) {
        _state.update { it.copy(showEqSheet = show) }
    }

    fun openTrackMenu(track: TrackItem?) {
        _state.update { it.copy(trackForMenu = track) }
    }

    // --- Authentication ---

    fun loginWithToken(rawInput: String, silent: Boolean = false) {
        val token = YandexMusicApi.extractTokenFromInput(rawInput)
        if (token.isBlank()) {
            showMessage("Вставьте OAuth-токен или ссылку редиректа", isError = true)
            return
        }
        pollDeviceJob?.cancel()
        _state.update { it.copy(authBusy = true, deviceSession = null) }
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching {
                    val client = YandexMusicApi(token)
                    val acc = client.accountStatus()
                    client to acc
                }
            }
            result.onSuccess { (client, acc) ->
                api = client
                updateConfig { it.copy(token = client.token) }
                _state.update { it.copy(account = acc, authBusy = false, deviceSession = null) }
                if (!silent) showMessage("Добро пожаловать, ${acc.displayName}!")
                loadInitialAccountData(acc.uid)
            }.onFailure { err ->
                _state.update { it.copy(authBusy = false) }
                showMessage("Ошибка входа: ${err.message ?: "проверьте токен"}", isError = true)
            }
        }
    }

    fun startDeviceCodeLogin() {
        pollDeviceJob?.cancel()
        _state.update { it.copy(authBusy = true, deviceSession = null) }
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching { YandexMusicApi.requestDeviceCode() }
            }
            result.onSuccess { session ->
                _state.update { it.copy(deviceSession = session, authBusy = false) }
                pollDeviceJob = viewModelScope.launch {
                    while (isActive) {
                        delay(session.intervalSec * 1000L)
                        val poll = withContext(Dispatchers.IO) {
                            YandexMusicApi.pollDeviceToken(session.deviceCode)
                        }
                        when (poll) {
                            is DevicePollResult.Pending -> Unit
                            is DevicePollResult.Token -> {
                                loginWithToken(poll.accessToken)
                                break
                            }
                            is DevicePollResult.Error -> {
                                _state.update { it.copy(deviceSession = null) }
                                showMessage("Ошибка входа по коду: ${poll.message}", isError = true)
                                break
                            }
                        }
                    }
                }
            }.onFailure { err ->
                _state.update { it.copy(authBusy = false) }
                showMessage("Не удалось получить код: ${err.message}", isError = true)
            }
        }
    }

    fun cancelDeviceLogin() {
        pollDeviceJob?.cancel()
        _state.update { it.copy(deviceSession = null, authBusy = false) }
    }

    fun logout() {
        pollDeviceJob?.cancel()
        mediaController?.stop()
        api = null
        updateConfig { it.copy(token = null) }
        _state.update {
            it.copy(
                account = null,
                likedTracks = emptyList(),
                likedIds = emptySet(),
                playlists = emptyList(),
                queue = emptyList(),
                currentIndex = -1,
                currentTrack = null,
                isPlaying = false,
                waveActive = false,
                positionMs = 0L,
                durationMs = 0L
            )
        }
        showMessage("Вы вышли из аккаунта")
    }

    private fun loadInitialAccountData(uid: Long) {
        viewModelScope.launch(Dispatchers.IO) {
            val client = api ?: return@launch
            runCatching { client.likedTrackIds(uid).toSet() }
                .onSuccess { ids -> _state.update { it.copy(likedIds = ids) } }
            runCatching { client.userPlaylists(uid) }
                .onSuccess { list -> _state.update { it.copy(playlists = list) } }
            runCatching { client.rotorDashboard() }
                .onSuccess { stations ->
                    _state.update { st ->
                        val cur = st.currentTrack
                        st.copy(
                            waveStations = stations,
                            waveChips = Stations.buildRankedStationList(
                                st.waveStationId, stations,
                                cur?.title.orEmpty(), cur?.artists.orEmpty(), cur?.album.orEmpty()
                            )
                        )
                    }
                }
        }
    }

    // --- My Wave (Rotor) ---

    fun startWave(stationId: String = _state.value.waveStationId, stationName: String = _state.value.waveStationName) {
        val client = api ?: run {
            showMessage("Сначала войдите в аккаунт", isError = true)
            setTab(MainTab.ACCOUNT)
            return
        }
        _state.update {
            it.copy(
                waveLoading = true,
                waveStationId = stationId,
                waveStationName = stationName,
                waveActive = true
            )
        }
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching { client.waveTracksForStation(stationId, null) }
            }
            result.onSuccess { batch ->
                _state.update { st ->
                    val chips = Stations.buildRankedStationList(
                        stationId, st.waveStations,
                        batch.tracks.firstOrNull()?.title.orEmpty(),
                        batch.tracks.firstOrNull()?.artists.orEmpty(),
                        batch.tracks.firstOrNull()?.album.orEmpty()
                    )
                    st.copy(
                        waveLoading = false,
                        waveBatchId = batch.batchId,
                        waveChips = chips,
                        queue = batch.tracks
                    )
                }
                withContext(Dispatchers.IO) {
                    client.waveFeedback(stationId, "radioStarted", batch.batchId)
                }
                if (batch.tracks.isNotEmpty()) {
                    playTrackAt(0)
                } else {
                    showMessage("Волна не вернула треки", isError = true)
                }
            }.onFailure { err ->
                _state.update { it.copy(waveLoading = false) }
                showMessage("Ошибка загрузки волны: ${err.message}", isError = true)
            }
        }
    }

    private fun fetchMoreWaveTracksIfNeeded() {
        val st = _state.value
        if (!st.waveActive || st.waveLoading) return
        if (st.queue.size - st.currentIndex > 3) return
        val client = api ?: return
        val lastId = st.queue.lastOrNull()?.id
        _state.update { it.copy(waveLoading = true) }
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching { client.waveTracksForStation(st.waveStationId, lastId) }
            }
            result.onSuccess { batch ->
                _state.update { cur ->
                    val existingIds = cur.queue.mapTo(HashSet()) { it.id }
                    val newTracks = batch.tracks.filter { existingIds.add(it.id) }
                    cur.copy(
                        waveLoading = false,
                        waveBatchId = batch.batchId.ifBlank { cur.waveBatchId },
                        queue = cur.queue + newTracks
                    )
                }
            }.onFailure {
                _state.update { it.copy(waveLoading = false) }
            }
        }
    }

    private fun sendWaveFeedback(eventType: String, track: TrackItem?) {
        val st = _state.value
        if (!st.waveActive) return
        val client = api ?: return
        val batchId = st.waveBatchId ?: return
        val playedSec = if (currentTrackStartedAtMs > 0L) {
            ((System.currentTimeMillis() - currentTrackStartedAtMs) / 1000f).coerceAtLeast(0f)
        } else 0f
        viewModelScope.launch(Dispatchers.IO) {
            client.waveFeedback(st.waveStationId, eventType, batchId, track, playedSec)
        }
    }

    // --- Playback ---

    fun playQueue(tracks: List<TrackItem>, startIndex: Int, fromWave: Boolean = false) {
        if (tracks.isEmpty()) return
        val idx = startIndex.coerceIn(0, tracks.lastIndex)
        _state.update { it.copy(queue = tracks, waveActive = fromWave) }
        playTrackAt(idx)
    }

    fun playTrackAt(index: Int) {
        val st = _state.value
        val track = st.queue.getOrNull(index) ?: return
        lastAutoAdvanceFromId = null
        currentTrackStartedAtMs = System.currentTimeMillis()

        val updatedRecent = ConfigStore.pushRecent(st.config.recentTracks, track.toHistoryEntry())
        updateConfig { it.copy(recentTracks = updatedRecent) }

        _state.update {
            val chips = Stations.buildRankedStationList(
                it.waveStationId, it.waveStations,
                track.title, track.artists, track.album
            )
            it.copy(
                currentIndex = index,
                currentTrack = track,
                isBuffering = true,
                durationMs = track.durationMs,
                positionMs = 0L,
                waveChips = chips
            )
        }

        sendWaveFeedback("trackStarted", track)
        extractAmbientColor(track)
        ensureLyricsLoaded(track)
        fetchMoreWaveTracksIfNeeded()

        viewModelScope.launch {
            val uriResult: Result<Uri> = withContext(Dispatchers.IO) {
                runCatching {
                    if (!track.localPath.isNullOrBlank()) {
                        Uri.parse(track.localPath)
                    } else {
                        val cached = trackCache.getFile(track.id)
                        if (cached != null) {
                            Uri.fromFile(cached)
                        } else {
                            val client = api ?: throw IllegalStateException("Не выполнен вход")
                            val streamUrl = client.resolveAudioUrl(track.id)
                            // Cache in background while streaming immediately for snappy playback
                            viewModelScope.launch(Dispatchers.IO) {
                                runCatching {
                                    val bytes = client.downloadAudioBytes(streamUrl)
                                    trackCache.put(track.id, bytes)
                                    _state.update {
                                        it.copy(
                                            cacheBytes = trackCache.totalBytes(),
                                            cacheCount = trackCache.fileCount()
                                        )
                                    }
                                }
                            }
                            Uri.parse(streamUrl)
                        }
                    }
                }
            }

            uriResult.onSuccess { uri ->
                val controller = mediaController ?: run {
                    showMessage("Аудиосервис ещё запускается", isError = true)
                    _state.update { it.copy(isBuffering = false) }
                    return@onSuccess
                }
                val metadata = MediaMetadata.Builder()
                    .setTitle(track.title)
                    .setArtist(track.artists)
                    .setAlbumTitle(track.album)
                    .apply {
                        track.coverUrl("400x400")?.let { setArtworkUri(Uri.parse(it)) }
                    }
                    .build()
                val mediaItem = MediaItem.Builder()
                    .setMediaId(track.id)
                    .setUri(uri)
                    .setMediaMetadata(metadata)
                    .build()
                controller.setMediaItem(mediaItem)
                controller.prepare()
                controller.play()
            }.onFailure { err ->
                _state.update { it.copy(isBuffering = false, isPlaying = false) }
                showMessage("Ошибка трека: ${err.message}", isError = true)
            }
        }
    }

    fun togglePlayPause() {
        val ctrl = mediaController ?: return
        if (_state.value.currentTrack == null) {
            if (_state.value.queue.isNotEmpty()) {
                playTrackAt(0)
            } else {
                startWave()
            }
            return
        }
        if (ctrl.isPlaying) ctrl.pause() else ctrl.play()
    }

    fun seekTo(ms: Long) {
        val ctrl = mediaController ?: return
        val target = ms.coerceIn(0L, _state.value.durationMs.coerceAtLeast(0L))
        ctrl.seekTo(target)
        _state.update { it.copy(positionMs = target) }
    }

    fun skipNext(userInitiated: Boolean = true) {
        val st = _state.value
        if (st.queue.isEmpty()) return
        if (userInitiated && st.currentTrack != null) {
            sendWaveFeedback("skip", st.currentTrack)
        }
        if (st.config.repeatMode == RepeatMode.ONE && !userInitiated && st.currentIndex >= 0) {
            playTrackAt(st.currentIndex)
            return
        }
        val nextIdx = if (st.config.shuffle && st.queue.size > 1) {
            var candidate = Random.nextInt(st.queue.size)
            if (candidate == st.currentIndex) candidate = (candidate + 1) % st.queue.size
            candidate
        } else {
            st.currentIndex + 1
        }
        if (nextIdx < st.queue.size) {
            playTrackAt(nextIdx)
        } else if (st.waveActive) {
            fetchMoreWaveTracksIfNeeded()
        } else if (st.config.repeatMode == RepeatMode.ALL) {
            playTrackAt(0)
        }
    }

    fun skipPrevious() {
        val st = _state.value
        if (st.positionMs > 4000L) {
            seekTo(0L)
            return
        }
        if (st.queue.isEmpty()) return
        val prevIdx = if (st.currentIndex > 0) st.currentIndex - 1 else 0
        playTrackAt(prevIdx)
    }

    fun toggleShuffle() {
        updateConfig { it.copy(shuffle = !it.shuffle) }
    }

    fun cycleRepeatMode() {
        updateConfig {
            val next = when (it.repeatMode) {
                RepeatMode.OFF -> RepeatMode.ALL
                RepeatMode.ALL -> RepeatMode.ONE
                RepeatMode.ONE -> RepeatMode.OFF
            }
            it.copy(repeatMode = next)
        }
    }

    fun setVolume(volume: Float) {
        val v = volume.coerceIn(0f, 1f)
        applyVolume(mediaController, v)
        updateConfig { it.copy(volume = v) }
    }

    fun addTrackToPlayNext(track: TrackItem) {
        _state.update { st ->
            val q = st.queue.toMutableList()
            val insertAt = if (st.currentIndex >= 0) (st.currentIndex + 1).coerceAtMost(q.size) else q.size
            q.add(insertAt, track)
            st.copy(queue = q)
        }
        showMessage("Добавлено следующим: ${track.title}")
    }

    fun playLocalFile(uri: Uri) {
        runCatching {
            app.contentResolver.takePersistableUriPermission(
                uri,
                android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION
            )
        }
        var displayName = "Локальный файл"
        app.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) {
                val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (idx >= 0) displayName = c.getString(idx).substringBeforeLast('.')
            }
        }
        val localTrack = TrackItem(
            id = "local_${uri.hashCode()}",
            title = displayName,
            artists = "Локальный файл",
            album = "",
            durationMs = 0L,
            available = true,
            localPath = uri.toString()
        )
        playQueue(listOf(localTrack), 0, fromWave = false)
    }

    // --- EQ & Normalization ---

    fun setEqEnabled(enabled: Boolean) {
        val cfg = updateConfig { it.copy(eqEnabled = enabled) }
        AudioEffectsBridge.update(cfg.eqEnabled, cfg.eqBands, cfg.normalizeAudio)
    }

    fun setEqBand(index: Int, db: Float) {
        val clamped = db.coerceIn(-12f, 12f)
        val cfg = updateConfig {
            val bands = it.eqBands.toMutableList()
            if (index in bands.indices) bands[index] = clamped
            it.copy(eqBands = bands, eqEnabled = true)
        }
        AudioEffectsBridge.update(cfg.eqEnabled, cfg.eqBands, cfg.normalizeAudio)
    }

    fun applyEqPreset(bands: List<Float>) {
        val cfg = updateConfig { it.copy(eqBands = bands, eqEnabled = true) }
        AudioEffectsBridge.update(cfg.eqEnabled, cfg.eqBands, cfg.normalizeAudio)
    }

    fun setNormalizeAudio(enabled: Boolean) {
        val cfg = updateConfig { it.copy(normalizeAudio = enabled) }
        AudioEffectsBridge.update(cfg.eqEnabled, cfg.eqBands, cfg.normalizeAudio)
    }

    // --- Likes, Search, Playlists ---

    fun toggleLike(track: TrackItem) {
        val client = api ?: return
        val uid = _state.value.account?.uid ?: return
        if (track.localPath != null) return
        val currentlyLiked = track.id in _state.value.likedIds
        val targetLike = !currentlyLiked

        // Optimistic update
        _state.update { st ->
            val newIds = if (targetLike) st.likedIds + track.id else st.likedIds - track.id
            val newLiked = if (targetLike) {
                listOf(track) + st.likedTracks.filter { it.id != track.id }
            } else {
                st.likedTracks.filter { it.id != track.id }
            }
            st.copy(likedIds = newIds, likedTracks = newLiked)
        }

        viewModelScope.launch(Dispatchers.IO) {
            runCatching { client.setLike(uid, track.id, targetLike) }
                .onFailure {
                    // Revert on failure
                    _state.update { st ->
                        val reverted = if (currentlyLiked) st.likedIds + track.id else st.likedIds - track.id
                        st.copy(likedIds = reverted)
                    }
                    showMessage("Не удалось обновить лайк", isError = true)
                }
        }
    }

    fun updateSearchQuery(query: String) {
        _state.update { it.copy(searchQuery = query) }
    }

    fun performSearch() {
        val q = _state.value.searchQuery.trim()
        if (q.isEmpty()) return
        val client = api ?: run {
            showMessage("Сначала войдите в аккаунт", isError = true)
            return
        }
        _state.update { it.copy(searchLoading = true) }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.searchAll(q) } }
            res.onSuccess { sr ->
                _state.update { it.copy(searchResults = sr, searchLoading = false) }
            }.onFailure { err ->
                _state.update { it.copy(searchLoading = false) }
                showMessage("Ошибка поиска: ${err.message}", isError = true)
            }
        }
    }

    fun openArtist(artist: ArtistItem) {
        val client = api ?: return
        _state.update {
            it.copy(
                activeTab = MainTab.COLLECTION,
                collectionSection = CollectionSection.ARTIST_DETAIL,
                collectionDetailTitle = artist.name,
                collectionLoading = true,
                detailTracks = emptyList()
            )
        }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.artistTracks(artist.id) } }
            res.onSuccess { list ->
                _state.update { it.copy(detailTracks = list, collectionLoading = false) }
            }.onFailure {
                _state.update { it.copy(collectionLoading = false) }
                showMessage("Не удалось загрузить треки артиста", isError = true)
            }
        }
    }

    fun openAlbum(album: AlbumItem) {
        val client = api ?: return
        _state.update {
            it.copy(
                activeTab = MainTab.COLLECTION,
                collectionSection = CollectionSection.ALBUM_DETAIL,
                collectionDetailTitle = album.title,
                collectionLoading = true,
                detailTracks = emptyList()
            )
        }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.albumTracks(album.id) } }
            res.onSuccess { list ->
                _state.update { it.copy(detailTracks = list, collectionLoading = false) }
            }.onFailure {
                _state.update { it.copy(collectionLoading = false) }
                showMessage("Не удалось загрузить альбом", isError = true)
            }
        }
    }

    fun loadLikedTracks() {
        val client = api ?: return
        val uid = _state.value.account?.uid ?: return
        _state.update { it.copy(collectionLoading = true) }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.likedTracks(uid) } }
            res.onSuccess { list ->
                _state.update {
                    it.copy(
                        likedTracks = list,
                        likedIds = list.mapTo(HashSet()) { t -> t.id },
                        collectionLoading = false
                    )
                }
            }.onFailure { err ->
                _state.update { it.copy(collectionLoading = false) }
                showMessage("Ошибка загрузки избранного: ${err.message}", isError = true)
            }
        }
    }

    fun loadPlaylists() {
        val client = api ?: return
        val uid = _state.value.account?.uid ?: return
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.userPlaylists(uid) } }
            res.onSuccess { list -> _state.update { it.copy(playlists = list) } }
        }
    }

    fun openPlaylist(playlist: PlaylistSummary) {
        val client = api ?: return
        val uid = _state.value.account?.uid ?: return
        _state.update {
            it.copy(
                collectionSection = CollectionSection.PLAYLIST_DETAIL,
                collectionDetailTitle = playlist.title,
                collectionLoading = true,
                detailTracks = emptyList()
            )
        }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.playlistTracks(uid, playlist.kind) } }
            res.onSuccess { list ->
                _state.update { it.copy(detailTracks = list, collectionLoading = false) }
            }.onFailure {
                _state.update { it.copy(collectionLoading = false) }
                showMessage("Ошибка загрузки плейлиста", isError = true)
            }
        }
    }

    fun createPlaylist(title: String) {
        val clean = title.trim()
        if (clean.isEmpty()) return
        val client = api ?: return
        val uid = _state.value.account?.uid ?: return
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.createPlaylist(uid, clean) } }
            res.onSuccess { created ->
                _state.update { it.copy(playlists = listOf(created) + it.playlists) }
                showMessage("Плейлист «$clean» создан")
            }.onFailure {
                showMessage("Не удалось создать плейлист", isError = true)
            }
        }
    }

    fun deletePlaylist(playlist: PlaylistSummary) {
        val client = api ?: return
        val uid = _state.value.account?.uid ?: return
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) { runCatching { client.deletePlaylist(uid, playlist.kind) } }
            res.onSuccess {
                _state.update { it.copy(playlists = it.playlists.filter { p -> p.kind != playlist.kind }) }
                showMessage("Плейлист удалён")
            }.onFailure {
                showMessage("Не удалось удалить плейлист", isError = true)
            }
        }
    }

    fun addTrackToPlaylist(track: TrackItem, playlist: PlaylistSummary) {
        val client = api ?: return
        val uid = _state.value.account?.uid ?: return
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                runCatching { client.addTrackToPlaylist(uid, playlist.kind, track.id, track.albumId) }
            }
            res.onSuccess {
                showMessage("Добавлено в «${playlist.title}»")
                loadPlaylists()
            }.onFailure {
                showMessage("Ошибка добавления в плейлист", isError = true)
            }
        }
    }

    // --- Lyrics ---

    fun ensureLyricsLoaded(track: TrackItem) {
        if (track.localPath != null) {
            _state.update { it.copy(lyrics = null, lyricsTrackId = track.id, lyricsLoading = false) }
            return
        }
        if (lyricsCache.containsKey(track.id)) {
            _state.update { it.copy(lyrics = lyricsCache[track.id], lyricsTrackId = track.id, lyricsLoading = false) }
            return
        }
        _state.update { it.copy(lyricsLoading = true, lyricsTrackId = track.id, lyrics = null) }
        viewModelScope.launch {
            val loaded = withContext(Dispatchers.IO) {
                LyricsApi.fetchLrclib(track.artists, track.title, track.durationMs)
                    ?: api?.yandexPlainLyrics(track.id)?.let { plain ->
                        LyricsData(
                            lines = LyricsApi.plainToLines(plain),
                            synced = false,
                            source = "Яндекс Музыка • текст"
                        )
                    }
            }
            lyricsCache[track.id] = loaded
            if (_state.value.currentTrack?.id == track.id) {
                _state.update { it.copy(lyrics = loaded, lyricsLoading = false, lyricsTrackId = track.id) }
            }
        }
    }

    // --- Theme, Cache, Updates ---

    fun setTheme(theme: AppTheme) {
        updateConfig { it.copy(theme = theme) }
    }

    fun clearCache() {
        trackCache.clear()
        _state.update { it.copy(cacheBytes = 0L, cacheCount = 0) }
        showMessage("Кэш треков очищен")
    }

    fun checkForUpdates() {
        _state.update { it.copy(updateStatus = "Проверка...", updateUrl = null) }
        viewModelScope.launch {
            val res = withContext(Dispatchers.IO) {
                Updater.checkLatestRelease(BuildConfig.VERSION_NAME)
            }
            when (res) {
                is UpdateCheckResult.UpToDate ->
                    _state.update { it.copy(updateStatus = "Актуальная версия (${res.tag})", updateUrl = null) }
                is UpdateCheckResult.UpdateAvailable ->
                    _state.update { it.copy(updateStatus = "Доступна версия ${res.tag}", updateUrl = res.url) }
                is UpdateCheckResult.Error ->
                    _state.update { it.copy(updateStatus = res.message, updateUrl = null) }
            }
        }
    }

    private fun extractAmbientColor(track: TrackItem) {
        val url = track.coverUrl("200x200") ?: run {
            _state.update { it.copy(ambientColor = Color(0xFFFFCC00)) }
            return
        }
        coverColorCache[url]?.let { cached ->
            _state.update { it.copy(ambientColor = cached) }
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val req = ImageRequest.Builder(app)
                    .data(url)
                    .allowHardware(false)
                    .size(48)
                    .build()
                val res = app.imageLoader.execute(req)
                if (res is SuccessResult) {
                    val bmp = (res.drawable as? BitmapDrawable)?.bitmap ?: return@runCatching
                    val color = computeDominantColor(bmp)
                    coverColorCache[url] = color
                    if (_state.value.currentTrack?.coverUrl("200x200") == url) {
                        _state.update { it.copy(ambientColor = color) }
                    }
                }
            }
        }
    }

    private fun computeDominantColor(bmp: Bitmap): Color {
        var rSum = 0L
        var gSum = 0L
        var bSum = 0L
        var count = 0L
        val step = (minOf(bmp.width, bmp.height) / 16).coerceAtLeast(1)
        for (y in 0 until bmp.height step step) {
            for (x in 0 until bmp.width step step) {
                val p = bmp.getPixel(x, y)
                val r = (p shr 16) and 0xFF
                val g = (p shr 8) and 0xFF
                val b = p and 0xFF
                val maxC = maxOf(r, g, b)
                val minC = minOf(r, g, b)
                if (maxC < 30 || (maxC - minC) < 18) continue
                rSum += r
                gSum += g
                bSum += b
                count++
            }
        }
        if (count == 0L) return Color(0xFFFFCC00)
        return Color(
            red = ((rSum / count) / 255f).coerceIn(0f, 1f),
            green = ((gSum / count) / 255f).coerceIn(0f, 1f),
            blue = ((bSum / count) / 255f).coerceIn(0f, 1f)
        )
    }

    private fun updateConfig(transform: (NativeConfig) -> NativeConfig): NativeConfig {
        val next = transform(_state.value.config)
        _state.update { it.copy(config = next) }
        configStore.save(next)
        return next
    }

    override fun onCleared() {
        positionJob?.cancel()
        pollDeviceJob?.cancel()
        mediaController?.release()
        mediaController = null
        super.onCleared()
    }
}
