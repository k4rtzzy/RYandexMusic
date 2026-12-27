package com.ryandexmusic.app

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.ryandexmusic.app.ui.*
import com.ryandexmusic.app.ui.theme.LocalRYPalette
import com.ryandexmusic.app.ui.theme.RYColors
import com.ryandexmusic.app.ui.theme.RYandexMusicTheme
import kotlinx.coroutines.delay

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        setContent {
            val vm: MusicViewModel = viewModel()
            val state by vm.state.collectAsStateWithLifecycle()

            // Request POST_NOTIFICATIONS on Android 13+ so media notification controls appear cleanly
            val notifLauncher = rememberLauncherForActivityResult(
                ActivityResultContracts.RequestPermission()
            ) {}
            LaunchedEffect(Unit) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    val granted = ContextCompat.checkSelfPermission(
                        this@MainActivity,
                        Manifest.permission.POST_NOTIFICATIONS
                    ) == PackageManager.PERMISSION_GRANTED
                    if (!granted) {
                        notifLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
                    }
                }
            }

            // Storage Access Framework picker for local audio files
            val localFilePicker = rememberLauncherForActivityResult(
                ActivityResultContracts.OpenDocument()
            ) { uri ->
                if (uri != null) vm.playLocalFile(uri)
            }

            // Auto-dismiss status banner after 3.5 seconds
            LaunchedEffect(state.statusMessage) {
                if (state.statusMessage != null) {
                    delay(3500L)
                    vm.clearMessage()
                }
            }

            // Handle system Back button nicely
            BackHandler(enabled = state.showNowPlaying || state.showEqSheet || state.activeTab != MainTab.WAVE) {
                when {
                    state.showEqSheet -> vm.setShowEqSheet(false)
                    state.showNowPlaying -> vm.setShowNowPlaying(false)
                    state.activeTab != MainTab.WAVE -> vm.setTab(MainTab.WAVE)
                }
            }

            RYandexMusicTheme(appTheme = state.config.theme) {
                val p = LocalRYPalette.current

                Scaffold(
                    containerColor = p.root,
                    contentWindowInsets = WindowInsets.safeDrawing,
                    bottomBar = {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .background(p.bar)
                                .navigationBarsPadding()
                        ) {
                            if (state.currentTrack != null && state.activeTab != MainTab.WAVE && !state.showNowPlaying) {
                                MiniPlayerBar(
                                    track = state.currentTrack!!,
                                    isPlaying = state.isPlaying,
                                    isBuffering = state.isBuffering,
                                    positionMs = state.positionMs,
                                    durationMs = state.durationMs,
                                    onOpen = { vm.setShowNowPlaying(true) },
                                    onPlayPause = vm::togglePlayPause,
                                    onNext = { vm.skipNext(userInitiated = true) }
                                )
                            }

                            NavigationBar(
                                containerColor = p.sidebar,
                                tonalElevation = 0.dp
                            ) {
                                val navItems = listOf(
                                    Triple(MainTab.WAVE, "Волна", Icons.Rounded.GraphicEq),
                                    Triple(MainTab.SEARCH, "Поиск", Icons.Rounded.Search),
                                    Triple(MainTab.COLLECTION, "Коллекция", Icons.Rounded.LibraryMusic),
                                    Triple(MainTab.LYRICS, "Текст", Icons.Rounded.Lyrics),
                                    Triple(MainTab.ACCOUNT, "Аккаунт", Icons.Rounded.Person)
                                )
                                navItems.forEach { (tab, label, icon) ->
                                    val selected = state.activeTab == tab
                                    NavigationBarItem(
                                        selected = selected,
                                        onClick = { vm.setTab(tab) },
                                        icon = { Icon(icon, contentDescription = label) },
                                        label = { Text(label, fontSize = 11.sp, maxLines = 1) },
                                        colors = NavigationBarItemDefaults.colors(
                                            selectedIconColor = p.accent,
                                            selectedTextColor = p.accent,
                                            unselectedIconColor = p.textMuted,
                                            unselectedTextColor = p.textMuted,
                                            indicatorColor = p.accent.copy(alpha = 0.14f)
                                        )
                                    )
                                }
                            }
                        }
                    }
                ) { innerPadding ->
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(innerPadding)
                    ) {
                        when (state.activeTab) {
                            MainTab.WAVE -> WaveScreen(
                                state = state,
                                onStartStation = { sid, name -> vm.startWave(sid, name) },
                                onPlayPause = vm::togglePlayPause,
                                onNext = { vm.skipNext(userInitiated = true) },
                                onPrev = vm::skipPrevious,
                                onSeek = vm::seekTo,
                                onToggleLike = { state.currentTrack?.let(vm::toggleLike) },
                                onToggleShuffle = vm::toggleShuffle,
                                onCycleRepeat = vm::cycleRepeatMode,
                                onVolumeChange = vm::setVolume,
                                onOpenEq = { vm.setShowEqSheet(true) },
                                onOpenLyrics = { vm.setTab(MainTab.LYRICS) },
                                onOpenQueue = {
                                    vm.setCollectionSection(CollectionSection.QUEUE)
                                    vm.setTab(MainTab.COLLECTION)
                                }
                            )

                            MainTab.SEARCH -> SearchScreen(
                                state = state,
                                onQueryChange = vm::updateSearchQuery,
                                onSearch = vm::performSearch,
                                onPlayTrack = { list, idx -> vm.playQueue(list, idx) },
                                onOpenArtist = vm::openArtist,
                                onOpenAlbum = vm::openAlbum,
                                onLike = vm::toggleLike,
                                onMore = vm::openTrackMenu
                            )

                            MainTab.COLLECTION -> CollectionScreen(
                                state = state,
                                onSelectSection = { vm.setCollectionSection(it) },
                                onPlayTrack = { list, idx -> vm.playQueue(list, idx) },
                                onRefreshLiked = vm::loadLikedTracks,
                                onOpenPlaylist = vm::openPlaylist,
                                onCreatePlaylist = vm::createPlaylist,
                                onDeletePlaylist = vm::deletePlaylist,
                                onPickLocalFile = { localFilePicker.launch(arrayOf("audio/*")) },
                                onLike = vm::toggleLike,
                                onMore = vm::openTrackMenu
                            )

                            MainTab.LYRICS -> LyricsScreen(
                                state = state,
                                onSeek = vm::seekTo
                            )

                            MainTab.ACCOUNT -> AccountScreen(
                                state = state,
                                onLoginToken = { vm.loginWithToken(it) },
                                onStartDeviceLogin = vm::startDeviceCodeLogin,
                                onCancelDeviceLogin = vm::cancelDeviceLogin,
                                onLogout = vm::logout,
                                onSetTheme = vm::setTheme,
                                onClearCache = vm::clearCache,
                                onOpenEq = { vm.setShowEqSheet(true) },
                                onCheckUpdates = vm::checkForUpdates
                            )
                        }

                        // Full-screen Now Playing overlay opened from MiniPlayerBar
                        if (state.showNowPlaying) {
                            Box(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .background(p.root)
                            ) {
                                WaveScreen(
                                    state = state,
                                    onStartStation = { sid, name -> vm.startWave(sid, name) },
                                    onPlayPause = vm::togglePlayPause,
                                    onNext = { vm.skipNext(userInitiated = true) },
                                    onPrev = vm::skipPrevious,
                                    onSeek = vm::seekTo,
                                    onToggleLike = { state.currentTrack?.let(vm::toggleLike) },
                                    onToggleShuffle = vm::toggleShuffle,
                                    onCycleRepeat = vm::cycleRepeatMode,
                                    onVolumeChange = vm::setVolume,
                                    onOpenEq = { vm.setShowEqSheet(true) },
                                    onOpenLyrics = {
                                        vm.setShowNowPlaying(false)
                                        vm.setTab(MainTab.LYRICS)
                                    },
                                    onOpenQueue = {
                                        vm.setShowNowPlaying(false)
                                        vm.setCollectionSection(CollectionSection.QUEUE)
                                        vm.setTab(MainTab.COLLECTION)
                                    },
                                    isFullSheet = true,
                                    onCloseSheet = { vm.setShowNowPlaying(false) }
                                )
                            }
                        }

                        // Status banner
                        state.statusMessage?.let { msg ->
                            Box(
                                modifier = Modifier
                                    .align(Alignment.TopCenter)
                                    .padding(top = 10.dp, start = 16.dp, end = 16.dp)
                                    .background(
                                        color = if (state.statusIsError) RYColors.Danger else p.card,
                                        shape = RoundedCornerShape(12.dp)
                                    )
                                    .clickable { vm.clearMessage() }
                                    .padding(horizontal = 16.dp, vertical = 10.dp)
                            ) {
                                Text(
                                    text = msg,
                                    color = if (state.statusIsError) Color.White else p.textPrimary,
                                    fontSize = 13.sp
                                )
                            }
                        }
                    }
                }

                // 10-band EQ modal sheet
                if (state.showEqSheet) {
                    EqBottomSheet(
                        eqEnabled = state.config.eqEnabled,
                        bandsDb = state.config.eqBands,
                        normalizeEnabled = state.config.normalizeAudio,
                        onDismiss = { vm.setShowEqSheet(false) },
                        onToggleEq = vm::setEqEnabled,
                        onBandChange = vm::setEqBand,
                        onSelectPreset = vm::applyEqPreset,
                        onToggleNormalize = vm::setNormalizeAudio
                    )
                }

                // Track context menu sheet
                state.trackForMenu?.let { track ->
                    TrackMenuBottomSheet(
                        track = track,
                        isLiked = track.id in state.likedIds,
                        playlists = state.playlists,
                        onDismiss = { vm.openTrackMenu(null) },
                        onLike = { vm.toggleLike(track) },
                        onPlayNext = { vm.addTrackToPlayNext(track) },
                        onAddToPlaylist = { pl -> vm.addTrackToPlaylist(track, pl) }
                    )
                }
            }
        }
    }
}
