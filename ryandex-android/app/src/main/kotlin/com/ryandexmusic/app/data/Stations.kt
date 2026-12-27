package com.ryandexmusic.app.data

import androidx.compose.ui.graphics.Color

data class PresetStation(
    val idType: String,
    val tag: String,
    val name: String,
    val colorRgb: Long,
    val cluster: String
) {
    fun stationId(): String = "$idType:$tag"
    fun color(): Color = Color(colorRgb or 0xFF000000L)
}

data class StationChip(
    val stationId: String,
    val name: String,
    val color: Color
)

object Stations {
    val PRESET_STATIONS: List<PresetStation> = listOf(
        // Hip-hop / Rap / Phonk / Trap (14)
        PresetStation("genre", "rusrap", "Русский рэп", 0xF97316, "hiphop"),
        PresetStation("genre", "foreignrap", "Зарубежный рэп", 0xFB923C, "hiphop"),
        PresetStation("genre", "phonk", "Фонк", 0xEF4444, "hiphop"),
        PresetStation("genre", "trap", "Трэп", 0xE11D48, "hiphop"),
        PresetStation("genre", "drill", "Дрилл", 0xBE123C, "hiphop"),
        PresetStation("genre", "rap", "Хип-хоп", 0xEA580C, "hiphop"),
        PresetStation("genre", "horrorcore", "Хорроркор", 0x2DD4BF, "hiphop"),
        PresetStation("genre", "cloudrap", "Клауд-рэп", 0xA855F7, "hiphop"),
        PresetStation("genre", "rnb", "R&B", 0xEC4899, "hiphop"),
        PresetStation("genre", "soul", "Соул", 0xF472B6, "hiphop"),
        PresetStation("genre", "funk", "Фанк", 0xF59E0B, "hiphop"),
        PresetStation("genre", "grime", "Грайм", 0x71717A, "hiphop"),
        PresetStation("genre", "abstracthiphop", "Абстрактный хип-хоп", 0x8B5CF6, "hiphop"),
        PresetStation("genre", "memphis", "Мемфис-рэп", 0xDC2626, "hiphop"),

        // Rock / Alt / Metal / Punk (18)
        PresetStation("genre", "rock", "Рок", 0xEF4444, "rock"),
        PresetStation("genre", "rusrock", "Русский рок", 0xF87171, "rock"),
        PresetStation("genre", "altrock", "Альт-рок", 0xD946EF, "rock"),
        PresetStation("genre", "alternative", "Альтернатива", 0xC026D3, "rock"),
        PresetStation("genre", "indie", "Инди", 0x14B8A6, "rock"),
        PresetStation("genre", "postpunk", "Пост-панк", 0x64748B, "rock"),
        PresetStation("genre", "punk", "Панк-рок", 0xF43F5E, "rock"),
        PresetStation("genre", "metal", "Метал", 0x94A3B8, "rock"),
        PresetStation("genre", "numetal", "Ню-метал", 0xB91C1C, "rock"),
        PresetStation("genre", "hardrock", "Хард-рок", 0xC2410C, "rock"),
        PresetStation("genre", "grunge", "Гранж", 0xA16207, "rock"),
        PresetStation("genre", "shoegaze", "Шугейз", 0x818CF8, "rock"),
        PresetStation("genre", "emo", "Эмо", 0xA21CAF, "rock"),
        PresetStation("genre", "prog", "Прог-рок", 0x0EA5E9, "rock"),
        PresetStation("genre", "classicmetal", "Хэви-метал", 0x475569, "rock"),
        PresetStation("genre", "deathmetal", "Дэт-метал", 0x7F1D1D, "rock"),
        PresetStation("genre", "metalcore", "Металкор", 0x991B1B, "rock"),
        PresetStation("genre", "garage", "Гаражный рок", 0xD97706, "rock"),

        // Electronic / Dance / Club (18)
        PresetStation("genre", "electronics", "Электроника", 0x06B6D4, "electronic"),
        PresetStation("genre", "dance", "Танцевальная", 0x22D3EE, "electronic"),
        PresetStation("genre", "house", "Хаус", 0x0EA5E9, "electronic"),
        PresetStation("genre", "deephouse", "Дип-хаус", 0x0284C7, "electronic"),
        PresetStation("genre", "techno", "Техно", 0x6366F1, "electronic"),
        PresetStation("genre", "trance", "Транс", 0x38BDF8, "electronic"),
        PresetStation("genre", "dnb", "Драм-н-бейс", 0x10B981, "electronic"),
        PresetStation("genre", "dubstep", "Дабстеп", 0x84CC16, "electronic"),
        PresetStation("genre", "synthwave", "Синтвейв", 0xE879F9, "electronic"),
        PresetStation("genre", "edm", "EDM", 0x3B82F6, "electronic"),
        PresetStation("genre", "ambient", "Эмбиент", 0x67E8F9, "chill"),
        PresetStation("genre", "lofi", "Лоу-фай", 0x93C5FD, "chill"),
        PresetStation("genre", "downtempo", "Даунтемпо", 0x5EEAD4, "chill"),
        PresetStation("genre", "breakbeat", "Брейкбит", 0x2DD4BF, "electronic"),
        PresetStation("genre", "hyperpop", "Гиперпоп", 0xF472B6, "electronic"),
        PresetStation("genre", "witchhouse", "Витч-хаус", 0x4C1D95, "electronic"),
        PresetStation("genre", "minimal", "Минимал-техно", 0x4F46E5, "electronic"),
        PresetStation("genre", "disco", "Диско", 0xFBBF24, "pop"),

        // Pop / Local / World (12)
        PresetStation("genre", "pop", "Поп", 0xFFCC00, "pop"),
        PresetStation("genre", "ruspop", "Русский поп", 0xFACC15, "pop"),
        PresetStation("genre", "foreignpop", "Зарубежный поп", 0xF59E0B, "pop"),
        PresetStation("genre", "kpop", "K-Pop", 0xF43F5E, "pop"),
        PresetStation("genre", "jpop", "J-Pop", 0xFB7185, "pop"),
        PresetStation("genre", "latinfolk", "Латино", 0xFB923C, "pop"),
        PresetStation("genre", "reggae", "Регги", 0x22C55E, "chill"),
        PresetStation("genre", "ska", "Ска", 0xA3E635, "rock"),
        PresetStation("genre", "chanson", "Шансон", 0xD97706, "pop"),
        PresetStation("genre", "bard", "Авторская песня", 0x84A98C, "chill"),
        PresetStation("genre", "estrada", "Эстрада", 0xE8B931, "pop"),
        PresetStation("genre", "newage", "Нью-эйдж", 0x34D399, "chill"),

        // Jazz / Classical / Blues / Acoustic (10)
        PresetStation("genre", "jazz", "Джаз", 0x38BDF8, "chill"),
        PresetStation("genre", "blues", "Блюз", 0x2563EB, "chill"),
        PresetStation("genre", "classical", "Классика", 0xCBD5E1, "chill"),
        PresetStation("genre", "neoclassical", "Неоклассика", 0xA5B4FC, "chill"),
        PresetStation("genre", "piano", "Фортепиано", 0xE2E8F0, "chill"),
        PresetStation("genre", "soundtrack", "Саундтреки", 0x8B5CF6, "chill"),
        PresetStation("genre", "anime", "Аниме", 0xEC4899, "pop"),
        PresetStation("genre", "folk", "Фолк", 0x16A34A, "chill"),
        PresetStation("genre", "country", "Кантри", 0xCA8A04, "rock"),
        PresetStation("genre", "acoustic", "Акустика", 0xF5D0A9, "chill"),

        // Moods (14)
        PresetStation("mood", "energetic", "Бодрое", 0xFF6B35, "energy"),
        PresetStation("mood", "calm", "Спокойное", 0x60A5FA, "chill"),
        PresetStation("mood", "happy", "Весёлое", 0xFBBF24, "pop"),
        PresetStation("mood", "sad", "Грустное", 0xA78BFA, "sad"),
        PresetStation("mood", "romantic", "Романтика", 0xF472B6, "chill"),
        PresetStation("mood", "dream", "Мечтательное", 0xC4B5FD, "chill"),
        PresetStation("mood", "aggressive", "Агрессивное", 0xDC2626, "rock"),
        PresetStation("mood", "summer", "Летнее", 0xFACC15, "pop"),
        PresetStation("mood", "winter", "Зимнее", 0x7DD3FC, "chill"),
        PresetStation("mood", "autumn", "Осеннее", 0xEA580C, "sad"),
        PresetStation("mood", "spring", "Весеннее", 0x4ADE80, "pop"),
        PresetStation("mood", "dark", "Тёмное", 0x6D28D9, "hiphop"),
        PresetStation("mood", "epic", "Эпичное", 0xD97706, "energy"),
        PresetStation("mood", "nostalgic", "Ностальгия", 0xC084FC, "sad"),

        // Activities (12)
        PresetStation("activity", "workout", "Тренировка", 0xEF4444, "energy"),
        PresetStation("activity", "run", "Для бега", 0xF97316, "energy"),
        PresetStation("activity", "driving", "В дорогу", 0x0EA5E9, "energy"),
        PresetStation("activity", "work-background", "Для работы", 0x38BDF8, "chill"),
        PresetStation("activity", "sleep", "Для сна", 0x6366F1, "chill"),
        PresetStation("activity", "party", "Вечеринка", 0xEC4899, "electronic"),
        PresetStation("activity", "gaming", "Для игр", 0x10B981, "electronic"),
        PresetStation("activity", "meditation", "Медитация", 0x2DD4BF, "chill"),
        PresetStation("activity", "wake-up", "Утреннее", 0xFBBF24, "pop"),
        PresetStation("activity", "reading", "Для чтения", 0x93C5FD, "chill"),
        PresetStation("activity", "night-drive", "Ночной драйв", 0x8B5CF6, "hiphop"),
        PresetStation("activity", "dinner", "За ужином", 0xF472B6, "chill"),

        // Eras (6)
        PresetStation("epoch", "the-2020s", "Хиты 2020-х", 0xFFCC00, "pop"),
        PresetStation("epoch", "the-2010s", "Хиты 2010-х", 0x38BDF8, "pop"),
        PresetStation("epoch", "the-2000s", "Хиты 2000-х", 0xF97316, "pop"),
        PresetStation("epoch", "the-1990s", "90-е", 0xA855F7, "rock"),
        PresetStation("epoch", "the-1980s", "80-е", 0xE879F9, "electronic"),
        PresetStation("epoch", "the-1970s", "70-е", 0xD97706, "rock")
    )

    fun inferCluster(title: String, artist: String, album: String): String {
        val text = "$title $artist $album".lowercase()
        if (listOf(
                "phonk", "фонк", "drift", "kordhell", "shadowraze", "lil", "rap", "рэп", "trap",
                "трэп", "drill", "дрилл", "mc ", "miyagi", "скрипт", "морген", "oxxxy",
                "og buda", "mayot", "kizaru", "big baby", "pharaoh", "saluki", "skryptonite",
                "21 savage", "travis", "future", "carti", "drake", "kendrick", "eminem", "yeat"
            ).any { text.contains(it) }
        ) return "hiphop"

        if (listOf(
                "rock", "рок", "metal", "метал", "punk", "панк", "grunge", "emo", "эмо", "kino",
                "кино", "цой", "король и шут", "киш", "сплин", "би-2", "ария", "нервы", "пошлая",
                "linkin", "nirvana", "rammstein", "slipknot", "metallica", "system", "radiohead",
                "post-punk", "молчат дома", "splean", "zemfira", "земфира", "три дня дождя"
            ).any { text.contains(it) }
        ) return "rock"

        if (listOf(
                "techno", "техно", "house", "хаус", "trance", "транс", "dnb", "dubstep", "edm",
                "synth", "синт", "club", "клуб", "remix", "ремикс", "edit", "mix", "slowed",
                "reverb", "nightcore", "electronic", "skrillex", "daft", "calvin", "avicii", "dj ",
                "tiesto", "martin garrix", "alan walker", "formula", "speed"
            ).any { text.contains(it) }
        ) return "electronic"

        if (listOf(
                "sleep", "сон", "calm", "piano", "пиан", "acoustic", "акуст", "ambient", "lofi",
                "lo-fi", "jazz", "джаз", "chill", "чилл", "rain", "дождь", "classical", "классик",
                "meditat", "relax", "soft"
            ).any { text.contains(it) }
        ) return "chill"

        if (listOf(
                "sad", "груст", "cry", "alone", "pain", "боль", "слез", "один", "ночь", "night",
                "miss", "sorry", "goodbye", "last", "broken", "heart", "love", "любов", "тоска"
            ).any { text.contains(it) }
        ) return "sad"

        var hash = 5381
        for (b in text.toByteArray(Charsets.UTF_8)) {
            hash = hash * 33 + (b.toInt() and 0xFF)
        }
        return when (Math.floorMod(hash, 6)) {
            0 -> "hiphop"
            1 -> "rock"
            2 -> "electronic"
            3 -> "pop"
            4 -> "chill"
            else -> "energy"
        }
    }

    fun buildRankedStationList(
        activeStationId: String,
        dashboardStations: List<WaveStation>,
        trackTitle: String,
        trackArtist: String,
        trackAlbum: String
    ): List<StationChip> {
        val seen = HashSet<String>()
        val out = ArrayList<StationChip>(PRESET_STATIONS.size + dashboardStations.size + 1)

        if (activeStationId != "user:onyourwave") {
            seen.add("user:onyourwave")
            out.add(StationChip("user:onyourwave", "Моя волна", Color(0xFFFFCC00)))
        }

        for (st in dashboardStations) {
            val sid = st.stationId()
            if (sid == "user:onyourwave" || !seen.add(sid)) continue
            val col = parseHexColor(st.colorHex) ?: Color(0xFFFFCC00)
            out.add(StationChip(sid, st.name, col))
        }

        val cluster = inferCluster(trackTitle, trackArtist, trackAlbum)
        var seed = 0
        for (b in "$trackTitle$trackArtist".toByteArray(Charsets.UTF_8)) {
            seed = seed * 31 + (b.toInt() and 0xFF)
        }

        val matching = PRESET_STATIONS.filter { it.cluster == cluster }
        if (matching.isNotEmpty()) {
            val rot = Math.floorMod(seed, matching.size)
            for (i in matching.indices) {
                val p = matching[(i + rot) % matching.size]
                val sid = p.stationId()
                if (seen.add(sid)) {
                    out.add(StationChip(sid, p.name, p.color()))
                }
            }
        }

        for (p in PRESET_STATIONS) {
            val sid = p.stationId()
            if (seen.add(sid)) {
                out.add(StationChip(sid, p.name, p.color()))
            }
        }
        return out
    }

    fun parseHexColor(hex: String?): Color? {
        val h = hex?.trim()?.removePrefix("#") ?: return null
        if (h.length != 6) return null
        val rgb = h.toLongOrNull(16) ?: return null
        return Color(rgb or 0xFF000000L)
    }
}
