package com.ryandexmusic.app.ui

import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ryandexmusic.app.BuildConfig
import com.ryandexmusic.app.data.*
import com.ryandexmusic.app.ui.theme.LocalRYPalette
import com.ryandexmusic.app.ui.theme.RYColors

@Composable
fun SearchScreen(
    state: MusicUiState,
    onQueryChange: (String) -> Unit,
    onSearch: () -> Unit,
    onPlayTrack: (List<TrackItem>, Int) -> Unit,
    onOpenArtist: (ArtistItem) -> Unit,
    onOpenAlbum: (AlbumItem) -> Unit,
    onLike: (TrackItem) -> Unit,
    onMore: (TrackItem) -> Unit
) {
    val p = LocalRYPalette.current
    val focusManager = LocalFocusManager.current

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(p.root)
            .padding(horizontal = 14.dp, vertical = 12.dp)
    ) {
        OutlinedTextField(
            value = state.searchQuery,
            onValueChange = onQueryChange,
            placeholder = { Text("Треки, артисты, альбомы...", color = p.textMuted) },
            singleLine = true,
            leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null, tint = p.textMuted) },
            trailingIcon = {
                if (state.searchQuery.isNotEmpty()) {
                    IconButton(onClick = { onQueryChange("") }) {
                        Icon(Icons.Rounded.Close, contentDescription = "Очистить", tint = p.textMuted)
                    }
                }
            },
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions = KeyboardActions(onSearch = {
                focusManager.clearFocus()
                onSearch()
            }),
            shape = RoundedCornerShape(14.dp),
            colors = OutlinedTextFieldDefaults.colors(
                focusedBorderColor = p.accent,
                unfocusedBorderColor = p.hairline,
                focusedContainerColor = p.card,
                unfocusedContainerColor = p.card,
                focusedTextColor = p.textPrimary,
                unfocusedTextColor = p.textPrimary,
                cursorColor = p.accent
            ),
            modifier = Modifier.fillMaxWidth()
        )

        Spacer(Modifier.height(10.dp))

        if (state.searchLoading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = p.accent)
            }
            return
        }

        val sr = state.searchResults
        if (sr.tracks.isEmpty() && sr.artists.isEmpty() && sr.albums.isEmpty()) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text(
                    "Введите запрос и нажмите «Поиск»",
                    color = p.textMuted,
                    fontSize = 14.sp
                )
            }
            return
        }

        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            verticalArrangement = Arrangement.spacedBy(4.dp),
            contentPadding = PaddingValues(bottom = 16.dp)
        ) {
            if (sr.artists.isNotEmpty()) {
                item {
                    Text(
                        "Артисты",
                        color = p.textSecondary,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 13.sp,
                        modifier = Modifier.padding(vertical = 6.dp, horizontal = 4.dp)
                    )
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(sr.artists, key = { it.id }) { artist ->
                            Box(
                                modifier = Modifier
                                    .clip(CircleShape)
                                    .background(p.card)
                                    .border(1.dp, p.hairline, CircleShape)
                                    .clickable { onOpenArtist(artist) }
                                    .padding(horizontal = 14.dp, vertical = 8.dp)
                            ) {
                                Text(artist.name, color = p.textPrimary, fontSize = 13.sp)
                            }
                        }
                    }
                    Spacer(Modifier.height(8.dp))
                }
            }

            if (sr.albums.isNotEmpty()) {
                item {
                    Text(
                        "Альбомы",
                        color = p.textSecondary,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 13.sp,
                        modifier = Modifier.padding(vertical = 6.dp, horizontal = 4.dp)
                    )
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        items(sr.albums, key = { it.id }) { album ->
                            Column(
                                modifier = Modifier
                                    .width(150.dp)
                                    .clip(RoundedCornerShape(12.dp))
                                    .background(p.card)
                                    .border(1.dp, p.hairline, RoundedCornerShape(12.dp))
                                    .clickable { onOpenAlbum(album) }
                                    .padding(10.dp)
                            ) {
                                Text(
                                    album.title,
                                    color = p.textPrimary,
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 13.sp,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                                Text(
                                    buildString {
                                        append(album.artists)
                                        if (album.year != null) append(" • ${album.year}")
                                    },
                                    color = p.textMuted,
                                    fontSize = 11.sp,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }
                        }
                    }
                    Spacer(Modifier.height(8.dp))
                }
            }

            if (sr.tracks.isNotEmpty()) {
                item {
                    Text(
                        "Треки",
                        color = p.textSecondary,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 13.sp,
                        modifier = Modifier.padding(vertical = 6.dp, horizontal = 4.dp)
                    )
                }
                itemsIndexed(sr.tracks, key = { idx, t -> "${t.id}_$idx" }) { idx, track ->
                    TrackRow(
                        track = track,
                        isCurrent = state.currentTrack?.id == track.id,
                        isLiked = track.id in state.likedIds,
                        onClick = { onPlayTrack(sr.tracks, idx) },
                        onLikeClick = { onLike(track) },
                        onMoreClick = { onMore(track) }
                    )
                }
            }
        }
    }
}

@Composable
fun CollectionScreen(
    state: MusicUiState,
    onSelectSection: (CollectionSection) -> Unit,
    onPlayTrack: (List<TrackItem>, Int) -> Unit,
    onRefreshLiked: () -> Unit,
    onOpenPlaylist: (PlaylistSummary) -> Unit,
    onCreatePlaylist: (String) -> Unit,
    onDeletePlaylist: (PlaylistSummary) -> Unit,
    onPickLocalFile: () -> Unit,
    onLike: (TrackItem) -> Unit,
    onMore: (TrackItem) -> Unit
) {
    val p = LocalRYPalette.current
    var showCreateDialog by remember { mutableStateOf(false) }
    var newPlaylistTitle by remember { mutableStateOf("") }

    if (showCreateDialog) {
        AlertDialog(
            onDismissRequest = { showCreateDialog = false },
            containerColor = p.card,
            title = { Text("Новый плейлист", color = p.textPrimary) },
            text = {
                OutlinedTextField(
                    value = newPlaylistTitle,
                    onValueChange = { newPlaylistTitle = it },
                    placeholder = { Text("Название", color = p.textMuted) },
                    singleLine = true,
                    colors = OutlinedTextFieldDefaults.colors(
                        focusedBorderColor = p.accent,
                        unfocusedBorderColor = p.hairline,
                        focusedTextColor = p.textPrimary,
                        unfocusedTextColor = p.textPrimary
                    )
                )
            },
            confirmButton = {
                TextButton(onClick = {
                    onCreatePlaylist(newPlaylistTitle)
                    newPlaylistTitle = ""
                    showCreateDialog = false
                }) { Text("Создать", color = p.accent) }
            },
            dismissButton = {
                TextButton(onClick = { showCreateDialog = false }) {
                    Text("Отмена", color = p.textSecondary)
                }
            }
        )
    }

    val isDetail = state.collectionSection == CollectionSection.PLAYLIST_DETAIL ||
        state.collectionSection == CollectionSection.ARTIST_DETAIL ||
        state.collectionSection == CollectionSection.ALBUM_DETAIL

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(p.root)
            .padding(horizontal = 12.dp, vertical = 10.dp)
    ) {
        if (isDetail) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically
            ) {
                IconButton(onClick = { onSelectSection(CollectionSection.LIKED) }) {
                    Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = "Назад", tint = p.textPrimary)
                }
                Text(
                    text = state.collectionDetailTitle,
                    color = p.textPrimary,
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f)
                )
            }
        } else {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                val tabs = listOf(
                    CollectionSection.LIKED to "Нравится",
                    CollectionSection.PLAYLISTS to "Плейлисты",
                    CollectionSection.HISTORY to "Недавно",
                    CollectionSection.QUEUE to "Очередь"
                )
                tabs.forEach { (sec, label) ->
                    val selected = state.collectionSection == sec
                    Box(
                        modifier = Modifier
                            .clip(CircleShape)
                            .background(if (selected) p.accent else p.card)
                            .border(1.dp, if (selected) p.accent else p.hairline, CircleShape)
                            .clickable { onSelectSection(sec) }
                            .padding(horizontal = 14.dp, vertical = 7.dp)
                    ) {
                        Text(
                            label,
                            color = if (selected) p.root else p.textPrimary,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium
                        )
                    }
                }
                Box(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(p.card)
                        .border(1.dp, p.hairline, CircleShape)
                        .clickable(onClick = onPickLocalFile)
                        .padding(horizontal = 12.dp, vertical = 7.dp)
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.FolderOpen, contentDescription = null, tint = p.textSecondary, modifier = Modifier.size(16.dp))
                        Spacer(Modifier.width(5.dp))
                        Text("Файл", color = p.textSecondary, fontSize = 13.sp)
                    }
                }
            }
        }

        Spacer(Modifier.height(10.dp))

        if (state.collectionLoading) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = p.accent)
            }
            return
        }

        when (state.collectionSection) {
            CollectionSection.LIKED -> {
                if (state.account == null) {
                    EmptyHint("Войдите в аккаунт во вкладке «Аккаунт»")
                } else if (state.likedTracks.isEmpty()) {
                    Column(
                        Modifier.fillMaxSize(),
                        verticalArrangement = Arrangement.Center,
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        Text("Треки не загружены", color = p.textMuted)
                        Spacer(Modifier.height(8.dp))
                        Button(
                            onClick = onRefreshLiked,
                            colors = ButtonDefaults.buttonColors(containerColor = p.accent, contentColor = p.root)
                        ) { Text("Загрузить коллекцию") }
                    }
                } else {
                    LazyColumn(contentPadding = PaddingValues(bottom = 16.dp)) {
                        itemsIndexed(state.likedTracks, key = { idx, t -> "${t.id}_$idx" }) { idx, track ->
                            TrackRow(
                                track = track,
                                isCurrent = state.currentTrack?.id == track.id,
                                isLiked = track.id in state.likedIds,
                                onClick = { onPlayTrack(state.likedTracks, idx) },
                                onLikeClick = { onLike(track) },
                                onMoreClick = { onMore(track) }
                            )
                        }
                    }
                }
            }

            CollectionSection.PLAYLISTS -> {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 4.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Ваши плейлисты (${state.playlists.size})", color = p.textSecondary, fontSize = 13.sp)
                    TextButton(onClick = { showCreateDialog = true }) {
                        Icon(Icons.Rounded.Add, contentDescription = null, tint = p.accent, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(4.dp))
                        Text("Создать", color = p.accent)
                    }
                }
                LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    items(state.playlists, key = { it.kind }) { pl ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(12.dp))
                                .background(p.card)
                                .border(1.dp, p.hairline, RoundedCornerShape(12.dp))
                                .clickable { onOpenPlaylist(pl) }
                                .padding(horizontal = 14.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Icon(Icons.Rounded.LibraryMusic, contentDescription = null, tint = p.accent, modifier = Modifier.size(24.dp))
                            Spacer(Modifier.width(12.dp))
                            Column(modifier = Modifier.weight(1f)) {
                                Text(pl.title, color = p.textPrimary, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                                Text("${pl.trackCount} треков", color = p.textMuted, fontSize = 12.sp)
                            }
                            IconButton(onClick = { onDeletePlaylist(pl) }) {
                                Icon(Icons.Rounded.DeleteOutline, contentDescription = "Удалить", tint = p.textMuted)
                            }
                        }
                    }
                }
            }

            CollectionSection.HISTORY -> {
                val history = state.config.recentTracks.map { it.toTrackItem() }
                if (history.isEmpty()) {
                    EmptyHint("История прослушиваний пуста")
                } else {
                    LazyColumn(contentPadding = PaddingValues(bottom = 16.dp)) {
                        itemsIndexed(history, key = { idx, t -> "${t.id}_$idx" }) { idx, track ->
                            TrackRow(
                                track = track,
                                isCurrent = state.currentTrack?.id == track.id,
                                isLiked = track.id in state.likedIds,
                                onClick = { onPlayTrack(history, idx) },
                                onLikeClick = { onLike(track) },
                                onMoreClick = { onMore(track) }
                            )
                        }
                    }
                }
            }

            CollectionSection.QUEUE -> {
                if (state.queue.isEmpty()) {
                    EmptyHint("Очередь пуста")
                } else {
                    LazyColumn(contentPadding = PaddingValues(bottom = 16.dp)) {
                        itemsIndexed(state.queue, key = { idx, t -> "${t.id}_$idx" }) { idx, track ->
                            TrackRow(
                                track = track,
                                isCurrent = idx == state.currentIndex,
                                isLiked = track.id in state.likedIds,
                                onClick = { onPlayTrack(state.queue, idx) },
                                onLikeClick = { onLike(track) },
                                onMoreClick = { onMore(track) }
                            )
                        }
                    }
                }
            }

            CollectionSection.PLAYLIST_DETAIL,
            CollectionSection.ARTIST_DETAIL,
            CollectionSection.ALBUM_DETAIL -> {
                if (state.detailTracks.isEmpty()) {
                    EmptyHint("Нет треков")
                } else {
                    LazyColumn(contentPadding = PaddingValues(bottom = 16.dp)) {
                        itemsIndexed(state.detailTracks, key = { idx, t -> "${t.id}_$idx" }) { idx, track ->
                            TrackRow(
                                track = track,
                                isCurrent = state.currentTrack?.id == track.id,
                                isLiked = track.id in state.likedIds,
                                onClick = { onPlayTrack(state.detailTracks, idx) },
                                onLikeClick = { onLike(track) },
                                onMoreClick = { onMore(track) }
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun EmptyHint(text: String) {
    val p = LocalRYPalette.current
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        Text(text, color = p.textMuted, fontSize = 14.sp, textAlign = TextAlign.Center)
    }
}

@Composable
fun LyricsScreen(
    state: MusicUiState,
    onSeek: (Long) -> Unit
) {
    val p = LocalRYPalette.current
    val track = state.currentTrack
    val lyrics = state.lyrics
    val listState = rememberLazyListState()

    val activeIdx = remember(lyrics, state.positionMs) {
        if (lyrics != null && lyrics.synced) {
            LyricsApi.activeLineIndex(lyrics.lines, state.positionMs)
        } else null
    }

    LaunchedEffect(activeIdx) {
        if (activeIdx != null && activeIdx >= 0) {
            listState.animateScrollToItem((activeIdx - 2).coerceAtLeast(0))
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(p.root)
            .padding(horizontal = 20.dp, vertical = 14.dp)
    ) {
        Text(
            text = track?.title ?: "Текст песни",
            color = p.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
        if (track != null) {
            Text(
                text = buildString {
                    append(track.artists)
                    if (lyrics != null) append(" • ${lyrics.source}")
                },
                color = p.textMuted,
                fontSize = 12.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
        Spacer(Modifier.height(14.dp))

        when {
            track == null -> EmptyHint("Включите трек, чтобы увидеть текст")
            state.lyricsLoading -> Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(color = p.accent)
            }
            lyrics == null || lyrics.lines.isEmpty() -> EmptyHint("Текст для этого трека не найден")
            else -> LazyColumn(
                state = listState,
                modifier = Modifier.fillMaxSize(),
                verticalArrangement = Arrangement.spacedBy(12.dp),
                contentPadding = PaddingValues(vertical = 24.dp)
            ) {
                itemsIndexed(lyrics.lines) { idx, line ->
                    val isActive = idx == activeIdx
                    Text(
                        text = line.text,
                        color = when {
                            isActive -> p.accent
                            !lyrics.synced -> p.textPrimary
                            activeIdx != null && idx < activeIdx -> p.textMuted
                            else -> p.textSecondary
                        },
                        fontSize = if (isActive) 22.sp else 17.sp,
                        fontWeight = if (isActive) FontWeight.Bold else FontWeight.Medium,
                        lineHeight = if (isActive) 28.sp else 23.sp,
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(8.dp))
                            .clickable(enabled = lyrics.synced) { onSeek(line.timeMs) }
                            .padding(vertical = 4.dp)
                    )
                }
            }
        }
    }
}

@Composable
fun AccountScreen(
    state: MusicUiState,
    onLoginToken: (String) -> Unit,
    onStartDeviceLogin: () -> Unit,
    onCancelDeviceLogin: () -> Unit,
    onLogout: () -> Unit,
    onSetTheme: (AppTheme) -> Unit,
    onClearCache: () -> Unit,
    onOpenEq: () -> Unit,
    onCheckUpdates: () -> Unit
) {
    val p = LocalRYPalette.current
    val context = LocalContext.current
    var tokenInput by remember { mutableStateOf("") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(p.root)
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        // Account card
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(16.dp))
                .background(p.card)
                .border(1.dp, p.hairline, RoundedCornerShape(16.dp))
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            val acc = state.account
            if (acc != null) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        modifier = Modifier
                            .size(46.dp)
                            .clip(CircleShape)
                            .background(p.accent.copy(alpha = 0.18f)),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(Icons.Rounded.Person, contentDescription = null, tint = p.accent)
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        Text(acc.displayName, color = p.textPrimary, fontWeight = FontWeight.Bold, fontSize = 17.sp)
                        Text(
                            "@${acc.login}" + if (acc.hasPlus) " • Яндекс Плюс" else "",
                            color = if (acc.hasPlus) p.accent else p.textSecondary,
                            fontSize = 13.sp
                        )
                    }
                }
                OutlinedButton(
                    onClick = onLogout,
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Text("Выйти из аккаунта", color = RYColors.Danger)
                }
            } else {
                Text("Вход в Яндекс Музыку", color = p.textPrimary, fontWeight = FontWeight.Bold, fontSize = 18.sp)
                Text(
                    "Токен хранится только локально на устройстве.",
                    color = p.textMuted,
                    fontSize = 12.sp
                )

                val dev = state.deviceSession
                if (dev != null) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(p.hover)
                            .padding(14.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(6.dp)
                    ) {
                        Text("Введите код на ya.ru/device:", color = p.textSecondary, fontSize = 13.sp)
                        Text(
                            dev.userCode,
                            color = p.accent,
                            fontSize = 28.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = 2.sp
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(
                                onClick = {
                                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(dev.verificationUrl)))
                                },
                                colors = ButtonDefaults.buttonColors(containerColor = p.accent, contentColor = p.root)
                            ) { Text("Открыть ya.ru/device") }
                            TextButton(onClick = onCancelDeviceLogin) {
                                Text("Отмена", color = p.textSecondary)
                            }
                        }
                    }
                } else {
                    Button(
                        onClick = onStartDeviceLogin,
                        enabled = !state.authBusy,
                        colors = ButtonDefaults.buttonColors(containerColor = p.accent, contentColor = p.root),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        if (state.authBusy) {
                            CircularProgressIndicator(color = p.root, strokeWidth = 2.dp, modifier = Modifier.size(18.dp))
                        } else {
                            Text("Войти по коду (ya.ru/device)", fontWeight = FontWeight.SemiBold)
                        }
                    }
                }

                HorizontalDivider(color = p.hairline)

                OutlinedTextField(
                    value = tokenInput,
                    onValueChange = { tokenInput = it },
                    placeholder = { Text("Или вставьте OAuth-токен / ссылку...", color = p.textMuted, fontSize = 13.sp) },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                    colors = OutlinedTextFieldDefaults.colors(
                        focusedBorderColor = p.accent,
                        unfocusedBorderColor = p.hairline,
                        focusedTextColor = p.textPrimary,
                        unfocusedTextColor = p.textPrimary
                    )
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(
                        onClick = { onLoginToken(tokenInput) },
                        enabled = tokenInput.isNotBlank() && !state.authBusy,
                        colors = ButtonDefaults.buttonColors(containerColor = p.hover, contentColor = p.textPrimary),
                        modifier = Modifier.weight(1f)
                    ) { Text("Войти по токену") }
                    OutlinedButton(
                        onClick = {
                            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(YandexMusicApi.OAUTH_URL)))
                        }
                    ) { Text("Получить", color = p.accent) }
                }
            }
        }

        // Theme & EQ settings
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(16.dp))
                .background(p.card)
                .border(1.dp, p.hairline, RoundedCornerShape(16.dp))
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Text("Оформление и звук", color = p.textPrimary, fontWeight = FontWeight.Bold, fontSize = 16.sp)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                val themes = listOf(AppTheme.GRAPHITE to "Графит", AppTheme.OLED to "OLED чёрная")
                themes.forEach { (theme, label) ->
                    val selected = state.config.theme == theme
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(10.dp))
                            .background(if (selected) p.accent else p.hover)
                            .clickable { onSetTheme(theme) }
                            .padding(vertical = 10.dp),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            label,
                            color = if (selected) p.root else p.textPrimary,
                            fontWeight = FontWeight.Medium,
                            fontSize = 14.sp
                        )
                    }
                }
            }
            OutlinedButton(onClick = onOpenEq, modifier = Modifier.fillMaxWidth()) {
                Icon(Icons.Rounded.Equalizer, contentDescription = null, tint = p.accent, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(8.dp))
                Text(
                    if (state.config.eqEnabled) "Эквалайзер (включён)" else "Открыть 10-полосный эквалайзер",
                    color = p.textPrimary
                )
            }
        }

        // Cache & Updates
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(16.dp))
                .background(p.card)
                .border(1.dp, p.hairline, RoundedCornerShape(16.dp))
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            val cacheMb = state.cacheBytes / (1024f * 1024f)
            Text("Кэш и обновления", color = p.textPrimary, fontWeight = FontWeight.Bold, fontSize = 16.sp)
            Text(
                "LRU-кэш: %.1f МБ / 500 МБ (%d треков)".format(cacheMb, state.cacheCount),
                color = p.textSecondary,
                fontSize = 13.sp
            )
            OutlinedButton(onClick = onClearCache, modifier = Modifier.fillMaxWidth()) {
                Text("Очистить кэш треков", color = p.textPrimary)
            }
            HorizontalDivider(color = p.hairline)
            Text("RYandexMusic Android v${BuildConfig.VERSION_NAME}", color = p.textMuted, fontSize = 12.sp)
            state.updateStatus?.let { msg ->
                Text(msg, color = p.accent, fontSize = 13.sp)
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = onCheckUpdates, modifier = Modifier.weight(1f)) {
                    Text("Проверить обновления", color = p.textPrimary)
                }
                state.updateUrl?.let { url ->
                    Button(
                        onClick = { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) },
                        colors = ButtonDefaults.buttonColors(containerColor = p.accent, contentColor = p.root)
                    ) { Text("Открыть") }
                }
            }
        }
    }
}
