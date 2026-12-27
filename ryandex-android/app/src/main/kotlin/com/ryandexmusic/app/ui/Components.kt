package com.ryandexmusic.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import com.ryandexmusic.app.data.EqPresets
import com.ryandexmusic.app.data.PlaylistSummary
import com.ryandexmusic.app.data.TrackItem
import com.ryandexmusic.app.ui.theme.LocalRYPalette
import com.ryandexmusic.app.ui.theme.RYColors

fun formatMs(ms: Long): String {
    val secs = (ms / 1000L).coerceAtLeast(0L)
    return "%d:%02d".format(secs / 60L, secs % 60L)
}

@Composable
fun CoverArt(
    url: String?,
    size: Dp,
    cornerRadius: Dp = 10.dp,
    modifier: Modifier = Modifier
) {
    val p = LocalRYPalette.current
    Box(
        modifier = modifier
            .size(size)
            .clip(RoundedCornerShape(cornerRadius))
            .background(p.card),
        contentAlignment = Alignment.Center
    ) {
        if (!url.isNullOrBlank()) {
            AsyncImage(
                model = url,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize()
            )
        } else {
            Icon(
                imageVector = Icons.Rounded.MusicNote,
                contentDescription = null,
                tint = p.textMuted,
                modifier = Modifier.size(size * 0.42f)
            )
        }
    }
}

@Composable
fun TrackRow(
    track: TrackItem,
    isCurrent: Boolean,
    isLiked: Boolean,
    onClick: () -> Unit,
    onLikeClick: () -> Unit,
    onMoreClick: () -> Unit
) {
    val p = LocalRYPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(if (isCurrent) p.hover.copy(alpha = 0.85f) else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        CoverArt(url = track.coverUrl("200x200"), size = 48.dp, cornerRadius = 8.dp)
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = track.title,
                color = if (isCurrent) p.accent else p.textPrimary,
                fontWeight = if (isCurrent) FontWeight.SemiBold else FontWeight.Medium,
                fontSize = 15.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Spacer(Modifier.height(2.dp))
            Text(
                text = track.artists.ifBlank { "Неизвестный исполнитель" },
                color = p.textSecondary,
                fontSize = 13.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
        if (track.durationMs > 0L) {
            Text(
                text = track.durationLabel(),
                color = p.textMuted,
                fontSize = 12.sp,
                modifier = Modifier.padding(horizontal = 6.dp)
            )
        }
        if (track.localPath == null) {
            IconButton(onClick = onLikeClick, modifier = Modifier.size(36.dp)) {
                Icon(
                    imageVector = if (isLiked) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                    contentDescription = "Нравится",
                    tint = if (isLiked) p.accent else p.textMuted,
                    modifier = Modifier.size(19.dp)
                )
            }
        }
        IconButton(onClick = onMoreClick, modifier = Modifier.size(36.dp)) {
            Icon(
                imageVector = Icons.Rounded.MoreVert,
                contentDescription = "Меню",
                tint = p.textMuted,
                modifier = Modifier.size(19.dp)
            )
        }
    }
}

@Composable
fun MiniPlayerBar(
    track: TrackItem,
    isPlaying: Boolean,
    isBuffering: Boolean,
    positionMs: Long,
    durationMs: Long,
    onOpen: () -> Unit,
    onPlayPause: () -> Unit,
    onNext: () -> Unit
) {
    val p = LocalRYPalette.current
    val progress = if (durationMs > 0L) (positionMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 1f) else 0f

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(p.bar)
            .clickable(onClick = onOpen)
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(2.dp)
                .background(p.hairline)
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(progress)
                    .fillMaxHeight()
                    .background(p.accent)
            )
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            CoverArt(url = track.coverUrl("200x200"), size = 42.dp, cornerRadius = 8.dp)
            Spacer(Modifier.width(12.dp))
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = track.title,
                    color = p.textPrimary,
                    fontSize = 14.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
                Text(
                    text = track.artists,
                    color = p.textSecondary,
                    fontSize = 12.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
            IconButton(onClick = onPlayPause) {
                if (isBuffering) {
                    CircularProgressIndicator(
                        color = p.accent,
                        strokeWidth = 2.dp,
                        modifier = Modifier.size(22.dp)
                    )
                } else {
                    Icon(
                        imageVector = if (isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = "Пауза / Воспроизведение",
                        tint = p.textPrimary,
                        modifier = Modifier.size(28.dp)
                    )
                }
            }
            IconButton(onClick = onNext) {
                Icon(
                    imageVector = Icons.Rounded.SkipNext,
                    contentDescription = "Следующий",
                    tint = p.textSecondary,
                    modifier = Modifier.size(24.dp)
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TrackMenuBottomSheet(
    track: TrackItem,
    isLiked: Boolean,
    playlists: List<PlaylistSummary>,
    onDismiss: () -> Unit,
    onLike: () -> Unit,
    onPlayNext: () -> Unit,
    onAddToPlaylist: (PlaylistSummary) -> Unit
) {
    val p = LocalRYPalette.current
    var showPlaylists by remember { mutableStateOf(false) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = p.card,
        contentColor = p.textPrimary
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .padding(bottom = 28.dp)
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                CoverArt(url = track.coverUrl("200x200"), size = 48.dp, cornerRadius = 8.dp)
                Spacer(Modifier.width(12.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(track.title, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(track.artists, color = p.textSecondary, fontSize = 13.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
            Spacer(Modifier.height(16.dp))
            HorizontalDivider(color = p.hairline)
            Spacer(Modifier.height(8.dp))

            if (!showPlaylists) {
                if (track.localPath == null) {
                    SheetActionItem(
                        icon = if (isLiked) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                        label = if (isLiked) "Убрать из «Мне нравится»" else "Добавить в «Мне нравится»",
                        iconTint = if (isLiked) p.accent else p.textPrimary
                    ) {
                        onLike()
                        onDismiss()
                    }
                }
                SheetActionItem(
                    icon = Icons.Rounded.QueueMusic,
                    label = "Воспроизвести следующим"
                ) {
                    onPlayNext()
                    onDismiss()
                }
                if (track.localPath == null && playlists.isNotEmpty()) {
                    SheetActionItem(
                        icon = Icons.Rounded.PlaylistAdd,
                        label = "Добавить в плейлист"
                    ) {
                        showPlaylists = true
                    }
                }
            } else {
                Text(
                    "Выберите плейлист",
                    fontWeight = FontWeight.SemiBold,
                    color = p.textSecondary,
                    fontSize = 13.sp,
                    modifier = Modifier.padding(vertical = 8.dp)
                )
                playlists.forEach { pl ->
                    SheetActionItem(
                        icon = Icons.Rounded.LibraryMusic,
                        label = "${pl.title} (${pl.trackCount})"
                    ) {
                        onAddToPlaylist(pl)
                        onDismiss()
                    }
                }
            }
        }
    }
}

@Composable
private fun SheetActionItem(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    iconTint: Color? = null,
    onClick: () -> Unit
) {
    val p = LocalRYPalette.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(10.dp))
            .clickable(onClick = onClick)
            .padding(vertical = 12.dp, horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(icon, contentDescription = null, tint = iconTint ?: p.textPrimary, modifier = Modifier.size(22.dp))
        Spacer(Modifier.width(14.dp))
        Text(label, color = p.textPrimary, fontSize = 15.sp)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EqBottomSheet(
    eqEnabled: Boolean,
    bandsDb: List<Float>,
    normalizeEnabled: Boolean,
    onDismiss: () -> Unit,
    onToggleEq: (Boolean) -> Unit,
    onBandChange: (Int, Float) -> Unit,
    onSelectPreset: (List<Float>) -> Unit,
    onToggleNormalize: (Boolean) -> Unit
) {
    val p = LocalRYPalette.current

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = p.card,
        contentColor = p.textPrimary
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp)
                .padding(bottom = 32.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text("10-полосный эквалайзер", fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Switch(
                    checked = eqEnabled,
                    onCheckedChange = onToggleEq,
                    colors = SwitchDefaults.colors(
                        checkedThumbColor = p.root,
                        checkedTrackColor = p.accent
                    )
                )
            }

            Spacer(Modifier.height(10.dp))
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                EqPresets.PRESETS.forEach { (name, presetBands) ->
                    val isSelected = bandsDb.zip(presetBands).all { kotlin.math.abs(it.first - it.second) < 0.2f }
                    Box(
                        modifier = Modifier
                            .clip(CircleShape)
                            .background(if (isSelected) p.accent else p.hover)
                            .border(1.dp, if (isSelected) p.accent else p.hairline, CircleShape)
                            .clickable { onSelectPreset(presetBands) }
                            .padding(horizontal = 14.dp, vertical = 7.dp)
                    ) {
                        Text(
                            text = name,
                            color = if (isSelected) p.root else p.textPrimary,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium
                        )
                    }
                }
            }

            Spacer(Modifier.height(16.dp))
            EqPresets.LABELS.forEachIndexed { idx, label ->
                val db = bandsDb.getOrElse(idx) { 0f }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        text = if (label.endsWith("k")) "${label} Гц" else "$label Гц",
                        color = p.textSecondary,
                        fontSize = 12.sp,
                        modifier = Modifier.width(56.dp)
                    )
                    Slider(
                        value = db,
                        onValueChange = { onBandChange(idx, it) },
                        valueRange = -12f..12f,
                        modifier = Modifier.weight(1f),
                        colors = SliderDefaults.colors(
                            thumbColor = p.accent,
                            activeTrackColor = p.accent,
                            inactiveTrackColor = p.hairline
                        )
                    )
                    Text(
                        text = "%+.1f".format(db),
                        color = if (kotlin.math.abs(db) > 0.1f) p.accent else p.textMuted,
                        fontSize = 12.sp,
                        modifier = Modifier.width(44.dp)
                    )
                }
            }

            Spacer(Modifier.height(12.dp))
            HorizontalDivider(color = p.hairline)
            Spacer(Modifier.height(12.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text("Нормализация громкости", fontWeight = FontWeight.Medium, fontSize = 15.sp)
                    Text(
                        "Мягкое усиление тихих треков (LoudnessEnhancer)",
                        color = p.textMuted,
                        fontSize = 12.sp
                    )
                }
                Switch(
                    checked = normalizeEnabled,
                    onCheckedChange = onToggleNormalize,
                    colors = SwitchDefaults.colors(
                        checkedThumbColor = p.root,
                        checkedTrackColor = p.accent
                    )
                )
            }
        }
    }
}
