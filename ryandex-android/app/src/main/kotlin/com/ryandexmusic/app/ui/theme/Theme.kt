package com.ryandexmusic.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import com.ryandexmusic.app.data.AppTheme

val LocalRYPalette = staticCompositionLocalOf {
    RYPalette(
        root = RYColors.GraphiteRoot,
        sidebar = RYColors.GraphiteSidebar,
        bar = RYColors.GraphiteBar,
        card = RYColors.GraphiteCard,
        hover = RYColors.GraphiteHover,
        hairline = RYColors.GraphiteHairline
    )
}

@Composable
fun RYandexMusicTheme(
    appTheme: AppTheme = AppTheme.GRAPHITE,
    content: @Composable () -> Unit
) {
    val palette = when (appTheme) {
        AppTheme.GRAPHITE -> RYPalette(
            root = RYColors.GraphiteRoot,
            sidebar = RYColors.GraphiteSidebar,
            bar = RYColors.GraphiteBar,
            card = RYColors.GraphiteCard,
            hover = RYColors.GraphiteHover,
            hairline = RYColors.GraphiteHairline
        )
        AppTheme.OLED -> RYPalette(
            root = RYColors.OledRoot,
            sidebar = RYColors.OledSidebar,
            bar = RYColors.OledBar,
            card = RYColors.OledCard,
            hover = RYColors.OledHover,
            hairline = RYColors.OledHairline
        )
    }

    val colorScheme = darkColorScheme(
        primary = palette.accent,
        onPrimary = palette.root,
        background = palette.root,
        onBackground = palette.textPrimary,
        surface = palette.card,
        onSurface = palette.textPrimary,
        surfaceVariant = palette.hover,
        onSurfaceVariant = palette.textSecondary,
        outline = palette.hairline,
        error = RYColors.Danger
    )

    CompositionLocalProvider(LocalRYPalette provides palette) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = Typography,
            content = content
        )
    }
}
