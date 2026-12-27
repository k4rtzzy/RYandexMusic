package com.ryandexmusic.app.ui

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.ryandexmusic.app.data.RepeatMode
import com.ryandexmusic.app.ui.theme.LocalRYPalette

@Composable
fun WaveScreen(
    state: MusicUiState,
    onStartStation: (String, String) -> Unit,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
    onPrev: () -> Unit,
    onSeek: (Long) -> Unit,
    onToggleLike: () -> Unit,
    onToggleShuffle: () -> Unit,
    onCycleRepeat: () -> Unit,
    onVolumeChange: (Float) -> Unit,
    onOpenEq: () -> Unit,
    onOpenLyrics: () -> Unit,
    onOpenQueue: () -> Unit,
    isFullSheet: Boolean = false,
    onCloseSheet: (() -> Unit)? = null
) {
    val p = LocalRYPalette.current
    val animatedAmbient by animateColorAsState(
        targetValue = state.ambientColor.copy(alpha = 0.28f),
        animationSpec = tween(700),
        label = "ambient"
    )
    val track = state.currentTrack
    val isLiked = track != null && track.id in state.likedIds

    var sliderOverride by remember { mutableStateOf<Float?>(null) }
    val duration = state.durationMs.coerceAtLeast(1L)
    val progress = sliderOverride ?: (state.positionMs.toFloat() / duration.toFloat()).coerceIn(0f, 1f)

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    colors = listOf(animatedAmbient, p.root, p.root),
                    startY = 0f,
                    endY = 950f
                )
            )
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp)
                .padding(top = 12.dp, bottom = 24.dp),
            horizontalAlignment = Alignment.CenterHorizontally
        ) {
            // Header
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                if (isFullSheet && onCloseSheet != null) {
                    IconButton(onClick = onCloseSheet) {
                        Icon(Icons.Rounded.KeyboardArrowDown, contentDescription = "Свернуть", tint = p.textPrimary)
                    }
                } else {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Box(
                            modifier = Modifier
                                .size(10.dp)
                                .clip(CircleShape)
                                .background(p.accent)
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(
                            text = state.waveStationName,
                            color = p.textPrimary,
                            fontSize = 19.sp,
                            fontWeight = FontWeight.Bold
                        )
                    }
                }

                Row(verticalAlignment = Alignment.CenterVertically) {
                    IconButton(onClick = onOpenLyrics) {
                        Icon(Icons.Rounded.Lyrics, contentDescription = "Текст", tint = p.textSecondary)
                    }
                    IconButton(onClick = onOpenQueue) {
                        Icon(Icons.Rounded.QueueMusic, contentDescription = "Очередь", tint = p.textSecondary)
                    }
                    IconButton(onClick = onOpenEq) {
                        Icon(
                            Icons.Rounded.Equalizer,
                            contentDescription = "Эквалайзер",
                            tint = if (state.config.eqEnabled) p.accent else p.textSecondary
                        )
                    }
                }
            }

            Spacer(Modifier.height(10.dp))

            // 104-station My Wave carousel
            LazyRow(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                contentPadding = PaddingValues(vertical = 4.dp)
            ) {
                items(state.waveChips, key = { it.stationId }) { chip ->
                    val selected = chip.stationId == state.waveStationId
                    Row(
                        modifier = Modifier
                            .clip(CircleShape)
                            .background(if (selected) chip.color.copy(alpha = 0.22f) else p.card.copy(alpha = 0.85f))
                            .border(
                                width = 1.dp,
                                color = if (selected) chip.color else p.hairline,
                                shape = CircleShape
                            )
                            .clickable { onStartStation(chip.stationId, chip.name) }
                            .padding(horizontal = 13.dp, vertical = 7.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Box(
                            modifier = Modifier
                                .size(7.dp)
                                .clip(CircleShape)
                                .background(chip.color)
                        )
                        Spacer(Modifier.width(7.dp))
                        Text(
                            text = chip.name,
                            color = if (selected) p.textPrimary else p.textSecondary,
                            fontSize = 13.sp,
                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                            maxLines = 1
                        )
                    }
                }
            }

            Spacer(Modifier.height(22.dp))

            // Big cover art
            CoverArt(
                url = track?.coverUrl("600x600"),
                size = 270.dp,
                cornerRadius = 20.dp
            )

            Spacer(Modifier.height(22.dp))

            // Track title & artist + Like button
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = track?.title ?: "Моя волна",
                        color = p.textPrimary,
                        fontSize = 22.sp,
                        fontWeight = FontWeight.Bold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                    Spacer(Modifier.height(3.dp))
                    Text(
                        text = track?.artists?.ifBlank { "Персональный поток" }
                            ?: "Выберите режим или нажмите Play",
                        color = p.textSecondary,
                        fontSize = 15.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
                if (track != null && track.localPath == null) {
                    IconButton(onClick = onToggleLike) {
                        Icon(
                            imageVector = if (isLiked) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                            contentDescription = "Нравится",
                            tint = if (isLiked) p.accent else p.textSecondary,
                            modifier = Modifier.size(28.dp)
                        )
                    }
                }
            }

            Spacer(Modifier.height(14.dp))

            // Progress scrubber
            Slider(
                value = progress,
                onValueChange = { sliderOverride = it },
                onValueChangeFinished = {
                    val target = sliderOverride
                    sliderOverride = null
                    if (target != null && state.durationMs > 0L) {
                        onSeek((target * state.durationMs).toLong())
                    }
                },
                colors = SliderDefaults.colors(
                    thumbColor = p.accent,
                    activeTrackColor = p.accent,
                    inactiveTrackColor = p.hairline
                ),
                modifier = Modifier.fillMaxWidth()
            )
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .offset(y = (-6).dp),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = formatMs(
                        if (sliderOverride != null) (sliderOverride!! * state.durationMs).toLong()
                        else state.positionMs
                    ),
                    color = p.textMuted,
                    fontSize = 12.sp
                )
                Text(
                    text = formatMs(state.durationMs),
                    color = p.textMuted,
                    fontSize = 12.sp
                )
            }

            Spacer(Modifier.height(10.dp))

            // Main playback controls
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceEvenly,
                verticalAlignment = Alignment.CenterVertically
            ) {
                IconButton(onClick = onToggleShuffle) {
                    Icon(
                        imageVector = Icons.Rounded.Shuffle,
                        contentDescription = "Перемешать",
                        tint = if (state.config.shuffle) p.accent else p.textMuted,
                        modifier = Modifier.size(24.dp)
                    )
                }
                IconButton(onClick = onPrev, modifier = Modifier.size(48.dp)) {
                    Icon(
                        imageVector = Icons.Rounded.SkipPrevious,
                        contentDescription = "Назад",
                        tint = p.textPrimary,
                        modifier = Modifier.size(34.dp)
                    )
                }
                Box(
                    modifier = Modifier
                        .size(68.dp)
                        .clip(CircleShape)
                        .background(p.accent)
                        .clickable(onClick = onPlayPause),
                    contentAlignment = Alignment.Center
                ) {
                    if (state.isBuffering || state.waveLoading && track == null) {
                        CircularProgressIndicator(
                            color = p.root,
                            strokeWidth = 3.dp,
                            modifier = Modifier.size(28.dp)
                        )
                    } else {
                        Icon(
                            imageVector = if (state.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            contentDescription = "Play / Pause",
                            tint = p.root,
                            modifier = Modifier.size(38.dp)
                        )
                    }
                }
                IconButton(onClick = onNext, modifier = Modifier.size(48.dp)) {
                    Icon(
                        imageVector = Icons.Rounded.SkipNext,
                        contentDescription = "Далее",
                        tint = p.textPrimary,
                        modifier = Modifier.size(34.dp)
                    )
                }
                IconButton(onClick = onCycleRepeat) {
                    val icon = when (state.config.repeatMode) {
                        RepeatMode.ONE -> Icons.Rounded.RepeatOne
                        else -> Icons.Rounded.Repeat
                    }
                    Icon(
                        imageVector = icon,
                        contentDescription = "Повтор",
                        tint = if (state.config.repeatMode != RepeatMode.OFF) p.accent else p.textMuted,
                        modifier = Modifier.size(24.dp)
                    )
                }
            }

            Spacer(Modifier.height(16.dp))

            // In-app perceptual volume slider (v^2.5)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(p.card.copy(alpha = 0.7f))
                    .padding(horizontal = 12.dp, vertical = 2.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                IconButton(
                    onClick = { onVolumeChange(if (state.config.volume > 0.01f) 0f else 0.7f) },
                    modifier = Modifier.size(32.dp)
                ) {
                    Icon(
                        imageVector = when {
                            state.config.volume < 0.01f -> Icons.Rounded.VolumeOff
                            state.config.volume < 0.5f -> Icons.Rounded.VolumeDown
                            else -> Icons.Rounded.VolumeUp
                        },
                        contentDescription = "Громкость",
                        tint = p.textSecondary,
                        modifier = Modifier.size(20.dp)
                    )
                }
                Slider(
                    value = state.config.volume,
                    onValueChange = onVolumeChange,
                    modifier = Modifier.weight(1f),
                    colors = SliderDefaults.colors(
                        thumbColor = p.textPrimary,
                        activeTrackColor = p.accent,
                        inactiveTrackColor = p.hairline
                    )
                )
                Text(
                    text = "${(state.config.volume * 100).toInt()}%",
                    color = p.textMuted,
                    fontSize = 12.sp,
                    textAlign = TextAlign.End,
                    modifier = Modifier.width(36.dp)
                )
            }
        }
    }
}
