package com.ryandexmusic.app.ui.theme

import androidx.compose.ui.graphics.Color

object RYColors {
    val Accent = Color(0xFFFFCC00)
    val AccentDark = Color(0xFFE5B800)

    // Graphite theme (default, exact match to ryandex-native)
    val GraphiteRoot = Color(0xFF111114)
    val GraphiteSidebar = Color(0xFF0B0B0D)
    val GraphiteBar = Color(0xFF0E0E11)
    val GraphiteCard = Color(0xFF18181C)
    val GraphiteHover = Color(0xFF222228)
    val GraphiteHairline = Color(0xFF222228)

    // OLED pure black theme
    val OledRoot = Color(0xFF000000)
    val OledSidebar = Color(0xFF000000)
    val OledBar = Color(0xFF050507)
    val OledCard = Color(0xFF0E0E12)
    val OledHover = Color(0xFF18181E)
    val OledHairline = Color(0xFF18181E)

    val TextPrimary = Color(0xFFF2F2F5)
    val TextSecondary = Color(0xFFB4B4BE)
    val TextMuted = Color(0xFF7E7E8A)
    val Danger = Color(0xFFEF4444)
    val Success = Color(0xFF22C55E)
}

data class RYPalette(
    val root: Color,
    val sidebar: Color,
    val bar: Color,
    val card: Color,
    val hover: Color,
    val hairline: Color,
    val accent: Color = RYColors.Accent,
    val textPrimary: Color = RYColors.TextPrimary,
    val textSecondary: Color = RYColors.TextSecondary,
    val textMuted: Color = RYColors.TextMuted
)
