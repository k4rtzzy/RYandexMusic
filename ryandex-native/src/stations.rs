use crate::api::WaveStation;
use eframe::egui::Color32;

/// A curated Yandex Music Rotor preset station.
pub struct PresetStation {
    pub id_type: &'static str,
    pub tag: &'static str,
    pub name: &'static str,
    pub color: (u8, u8, u8),
    /// Style cluster for matching related stations to the current track.
    pub cluster: &'static str,
}

impl PresetStation {
    pub fn station_id(&self) -> String {
        format!("{}:{}", self.id_type, self.tag)
    }

    pub fn color32(&self) -> Color32 {
        Color32::from_rgb(self.color.0, self.color.1, self.color.2)
    }
}

/// 104 curated Rotor stations across genres, moods, activities, and eras.
pub const PRESET_STATIONS: &[PresetStation] = &[
    // --- Hip-hop / Rap / Phonk / Trap (14) ---
    PresetStation { id_type: "genre", tag: "rusrap", name: "Русский рэп", color: (0xF9, 0x73, 0x16), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "foreignrap", name: "Зарубежный рэп", color: (0xFB, 0x92, 0x3C), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "phonk", name: "Фонк", color: (0xEF, 0x44, 0x44), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "trap", name: "Трэп", color: (0xE1, 0x1D, 0x48), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "drill", name: "Дрилл", color: (0xBE, 0x12, 0x3C), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "rap", name: "Хип-хоп", color: (0xEA, 0x58, 0x0C), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "horrorcore", name: "Хорроркор", color: (0x2D, 0xD4, 0xBF), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "cloudrap", name: "Клауд-рэп", color: (0xA8, 0x55, 0xF7), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "rnb", name: "R&B", color: (0xEC, 0x48, 0x99), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "soul", name: "Соул", color: (0xF4, 0x72, 0xB6), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "funk", name: "Фанк", color: (0xF5, 0x9E, 0x0B), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "grime", name: "Грайм", color: (0x71, 0x71, 0x7A), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "abstracthiphop", name: "Абстрактный хип-хоп", color: (0x8B, 0x5C, 0xF6), cluster: "hiphop" },
    PresetStation { id_type: "genre", tag: "memphis", name: "Мемфис-рэп", color: (0xDC, 0x26, 0x26), cluster: "hiphop" },

    // --- Rock / Alt / Metal / Punk (18) ---
    PresetStation { id_type: "genre", tag: "rock", name: "Рок", color: (0xEF, 0x44, 0x44), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "rusrock", name: "Русский рок", color: (0xF8, 0x71, 0x71), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "altrock", name: "Альт-рок", color: (0xD9, 0x46, 0xEF), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "alternative", name: "Альтернатива", color: (0xC0, 0x26, 0xD3), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "indie", name: "Инди", color: (0x14, 0xB8, 0xA6), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "postpunk", name: "Пост-панк", color: (0x64, 0x74, 0x8B), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "punk", name: "Панк-рок", color: (0xF4, 0x3F, 0x5E), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "metal", name: "Метал", color: (0x94, 0xA3, 0xB8), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "numetal", name: "Ню-метал", color: (0xB9, 0x1C, 0x1C), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "hardrock", name: "Хард-рок", color: (0xC2, 0x41, 0x0C), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "grunge", name: "Гранж", color: (0xA1, 0x62, 0x07), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "shoegaze", name: "Шугейз", color: (0x81, 0x8C, 0xF8), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "emo", name: "Эмо", color: (0xA2, 0x1C, 0xAF), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "prog", name: "Прог-рок", color: (0x0E, 0xA5, 0xE9), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "classicmetal", name: "Хэви-метал", color: (0x47, 0x55, 0x69), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "deathmetal", name: "Дэт-метал", color: (0x7F, 0x1D, 0x1D), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "metalcore", name: "Металкор", color: (0x99, 0x1B, 0x1B), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "garage", name: "Гаражный рок", color: (0xD9, 0x77, 0x06), cluster: "rock" },

    // --- Electronic / Dance / Club (18) ---
    PresetStation { id_type: "genre", tag: "electronics", name: "Электроника", color: (0x06, 0xB6, 0xD4), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "dance", name: "Танцевальная", color: (0x22, 0xD3, 0xEE), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "house", name: "Хаус", color: (0x0E, 0xA5, 0xE9), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "deephouse", name: "Дип-хаус", color: (0x02, 0x84, 0xC7), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "techno", name: "Техно", color: (0x63, 0x66, 0xF1), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "trance", name: "Транс", color: (0x38, 0xBD, 0xF8), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "dnb", name: "Драм-н-бейс", color: (0x10, 0xB9, 0x81), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "dubstep", name: "Дабстеп", color: (0x84, 0xCC, 0x16), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "synthwave", name: "Синтвейв", color: (0xE8, 0x79, 0xF9), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "edm", name: "EDM", color: (0x3B, 0x82, 0xF6), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "ambient", name: "Эмбиент", color: (0x67, 0xE8, 0xF9), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "lofi", name: "Лоу-фай", color: (0x93, 0xC5, 0xFD), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "downtempo", name: "Даунтемпо", color: (0x5E, 0xEA, 0xD4), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "breakbeat", name: "Брейкбит", color: (0x2D, 0xD4, 0xBF), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "hyperpop", name: "Гиперпоп", color: (0xF4, 0x72, 0xB6), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "witchhouse", name: "Витч-хаус", color: (0x4C, 0x1D, 0x95), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "minimal", name: "Минимал-техно", color: (0x4F, 0x46, 0xE5), cluster: "electronic" },
    PresetStation { id_type: "genre", tag: "disco", name: "Диско", color: (0xFB, 0xBF, 0x24), cluster: "pop" },

    // --- Pop / Local / World (12) ---
    PresetStation { id_type: "genre", tag: "pop", name: "Поп", color: (0xFF, 0xCC, 0x00), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "ruspop", name: "Русский поп", color: (0xFA, 0xCC, 0x15), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "foreignpop", name: "Зарубежный поп", color: (0xF5, 0x9E, 0x0B), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "kpop", name: "K-Pop", color: (0xF4, 0x3F, 0x5E), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "jpop", name: "J-Pop", color: (0xFB, 0x71, 0x85), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "latinfolk", name: "Латино", color: (0xFB, 0x92, 0x3C), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "reggae", name: "Регги", color: (0x22, 0xC5, 0x5E), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "ska", name: "Ска", color: (0xA3, 0xE6, 0x35), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "chanson", name: "Шансон", color: (0xD9, 0x77, 0x06), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "bard", name: "Авторская песня", color: (0x84, 0xA9, 0x8C), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "estrada", name: "Эстрада", color: (0xE8, 0xB9, 0x31), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "newage", name: "Нью-эйдж", color: (0x34, 0xD3, 0x99), cluster: "chill" },

    // --- Jazz / Classical / Blues / Acoustic (10) ---
    PresetStation { id_type: "genre", tag: "jazz", name: "Джаз", color: (0x38, 0xBD, 0xF8), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "blues", name: "Блюз", color: (0x25, 0x63, 0xEB), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "classical", name: "Классика", color: (0xCB, 0xD5, 0xE1), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "neoclassical", name: "Неоклассика", color: (0xA5, 0xB4, 0xFC), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "piano", name: "Фортепиано", color: (0xE2, 0xE8, 0xF0), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "soundtrack", name: "Саундтреки", color: (0x8B, 0x5C, 0xF6), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "anime", name: "Аниме", color: (0xEC, 0x48, 0x99), cluster: "pop" },
    PresetStation { id_type: "genre", tag: "folk", name: "Фолк", color: (0x16, 0xA3, 0x4A), cluster: "chill" },
    PresetStation { id_type: "genre", tag: "country", name: "Кантри", color: (0xCA, 0x8A, 0x04), cluster: "rock" },
    PresetStation { id_type: "genre", tag: "acoustic", name: "Акустика", color: (0xF5, 0xD0, 0xA9), cluster: "chill" },

    // --- Moods (14) ---
    PresetStation { id_type: "mood", tag: "energetic", name: "Бодрое", color: (0xFF, 0x6B, 0x35), cluster: "energy" },
    PresetStation { id_type: "mood", tag: "calm", name: "Спокойное", color: (0x60, 0xA5, 0xFA), cluster: "chill" },
    PresetStation { id_type: "mood", tag: "happy", name: "Весёлое", color: (0xFB, 0xBF, 0x24), cluster: "pop" },
    PresetStation { id_type: "mood", tag: "sad", name: "Грустное", color: (0xA7, 0x8B, 0xFA), cluster: "sad" },
    PresetStation { id_type: "mood", tag: "romantic", name: "Романтика", color: (0xF4, 0x72, 0xB6), cluster: "chill" },
    PresetStation { id_type: "mood", tag: "dream", name: "Мечтательное", color: (0xC4, 0xB5, 0xFD), cluster: "chill" },
    PresetStation { id_type: "mood", tag: "aggressive", name: "Агрессивное", color: (0xDC, 0x26, 0x26), cluster: "rock" },
    PresetStation { id_type: "mood", tag: "summer", name: "Летнее", color: (0xFA, 0xCC, 0x15), cluster: "pop" },
    PresetStation { id_type: "mood", tag: "winter", name: "Зимнее", color: (0x7D, 0xD3, 0xFC), cluster: "chill" },
    PresetStation { id_type: "mood", tag: "autumn", name: "Осеннее", color: (0xEA, 0x58, 0x0C), cluster: "sad" },
    PresetStation { id_type: "mood", tag: "spring", name: "Весеннее", color: (0x4A, 0xDE, 0x80), cluster: "pop" },
    PresetStation { id_type: "mood", tag: "dark", name: "Тёмное", color: (0x6D, 0x28, 0xD9), cluster: "hiphop" },
    PresetStation { id_type: "mood", tag: "epic", name: "Эпичное", color: (0xD9, 0x77, 0x06), cluster: "energy" },
    PresetStation { id_type: "mood", tag: "nostalgic", name: "Ностальгия", color: (0xC0, 0x84, 0xFC), cluster: "sad" },

    // --- Activities (12) ---
    PresetStation { id_type: "activity", tag: "workout", name: "Тренировка", color: (0xEF, 0x44, 0x44), cluster: "energy" },
    PresetStation { id_type: "activity", tag: "run", name: "Для бега", color: (0xF9, 0x73, 0x16), cluster: "energy" },
    PresetStation { id_type: "activity", tag: "driving", name: "В дорогу", color: (0x0E, 0xA5, 0xE9), cluster: "energy" },
    PresetStation { id_type: "activity", tag: "work-background", name: "Для работы", color: (0x38, 0xBD, 0xF8), cluster: "chill" },
    PresetStation { id_type: "activity", tag: "sleep", name: "Для сна", color: (0x63, 0x66, 0xF1), cluster: "chill" },
    PresetStation { id_type: "activity", tag: "party", name: "Вечеринка", color: (0xEC, 0x48, 0x99), cluster: "electronic" },
    PresetStation { id_type: "activity", tag: "gaming", name: "Для игр", color: (0x10, 0xB9, 0x81), cluster: "electronic" },
    PresetStation { id_type: "activity", tag: "meditation", name: "Медитация", color: (0x2D, 0xD4, 0xBF), cluster: "chill" },
    PresetStation { id_type: "activity", tag: "wake-up", name: "Утреннее", color: (0xFB, 0xBF, 0x24), cluster: "pop" },
    PresetStation { id_type: "activity", tag: "reading", name: "Для чтения", color: (0x93, 0xC5, 0xFD), cluster: "chill" },
    PresetStation { id_type: "activity", tag: "night-drive", name: "Ночной драйв", color: (0x8B, 0x5C, 0xF6), cluster: "hiphop" },
    PresetStation { id_type: "activity", tag: "dinner", name: "За ужином", color: (0xF4, 0x72, 0xB6), cluster: "chill" },

    // --- Eras (6) ---
    PresetStation { id_type: "epoch", tag: "the-2020s", name: "Хиты 2020-х", color: (0xFF, 0xCC, 0x00), cluster: "pop" },
    PresetStation { id_type: "epoch", tag: "the-2010s", name: "Хиты 2010-х", color: (0x38, 0xBD, 0xF8), cluster: "pop" },
    PresetStation { id_type: "epoch", tag: "the-2000s", name: "Хиты 2000-х", color: (0xF9, 0x73, 0x16), cluster: "pop" },
    PresetStation { id_type: "epoch", tag: "the-1990s", name: "90-е", color: (0xA8, 0x55, 0xF7), cluster: "rock" },
    PresetStation { id_type: "epoch", tag: "the-1980s", name: "80-е", color: (0xE8, 0x79, 0xF9), cluster: "electronic" },
    PresetStation { id_type: "epoch", tag: "the-1970s", name: "70-е", color: (0xD9, 0x77, 0x06), cluster: "rock" },
];

/// Infers the dominant style cluster from the currently playing track's metadata.
pub fn infer_cluster(title: &str, artist: &str, album: &str) -> &'static str {
    let text = format!("{title} {artist} {album}").to_lowercase();

    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));

    if has(&[
        "phonk", "фонк", "drift", "kordhell", "shadowraze", "lil", "rap", "рэп", "trap",
        "трэп", "drill", "дрилл", "mc ", "miyagi", "скрипт", "морген", "oxxxy",
        "og buda", "mayot", "kizaru", "big baby", "pharaoh", "saluki", "skryptonite",
        "21 savage", "travis", "future", "carti", "drake", "kendrick", "eminem", "yeat",
    ]) {
        return "hiphop";
    }
    if has(&[
        "rock", "рок", "metal", "метал", "punk", "панк", "grunge", "emo", "эмо", "kino",
        "кино", "цой", "король и шут", "киш", "сплин", "би-2", "ария", "нервы", "пошлая",
        "linkin", "nirvana", "rammstein", "slipknot", "metallica", "system", "radiohead",
        "post-punk", "молчат дома", "splean", "zemfira", "земфира", "три дня дождя",
    ]) {
        return "rock";
    }
    if has(&[
        "techno", "техно", "house", "хаус", "trance", "транс", "dnb", "dubstep", "edm",
        "synth", "синт", "club", "клуб", "remix", "ремикс", "edit", "mix", "slowed",
        "reverb", "nightcore", "electronic", "skrillex", "daft", "calvin", "avicii", "dj ",
        "tiesto", "martin garrix", "alan walker", "formula", "speed",
    ]) {
        return "electronic";
    }
    if has(&[
        "sleep", "сон", "calm", "piano", "пиан", "acoustic", "акуст", "ambient", "lofi",
        "lo-fi", "jazz", "джаз", "chill", "чилл", "rain", "дождь", "classical", "классик",
        "meditat", "relax", "soft",
    ]) {
        return "chill";
    }
    if has(&[
        "sad", "груст", "cry", "alone", "pain", "боль", "слез", "один", "ночь", "night",
        "miss", "sorry", "goodbye", "last", "broken", "heart", "love", "любов", "тоска",
    ]) {
        return "sad";
    }

    // Deterministic gentle variety based on track text hash
    let hash: usize = text.bytes().fold(5381usize, |acc, b| acc.wrapping_mul(33).wrapping_add(b as usize));
    match hash % 6 {
        0 => "hiphop",
        1 => "rock",
        2 => "electronic",
        3 => "pop",
        4 => "chill",
        _ => "energy",
    }
}

/// Maps virtual My Wave mode IDs (`wave:favorite`, `wave:discover`, `wave:popular`)
/// to the real Rotor station (`user:onyourwave`) and optional `settings2` diversity value.
pub fn resolve_wave_mode(station_id: &str) -> (&str, Option<&'static str>) {
    match station_id {
        "wave:favorite" => ("user:onyourwave", Some("favorite")),
        "wave:discover" => ("user:onyourwave", Some("discover")),
        "wave:popular" => ("user:onyourwave", Some("popular")),
        "user:onyourwave" => ("user:onyourwave", Some("default")),
        other => (other, None),
    }
}

/// Builds a deduplicated, context-ranked list of 100+ station chips for "Моя волна":
/// 1. Reset chip ("Моя волна") if a non-default station/mode is active
/// 2. Official My Wave diversity modes ("Любимое", "Незнакомое", "Популярное")
/// 3. Personalized stations from Yandex `/rotor/stations/dashboard`
/// 4. Curated presets matching the current track's style cluster
/// 5. Remaining curated presets (always keeping total ~100+)
pub fn build_ranked_station_list(
    active_station_id: &str,
    dashboard_stations: &[WaveStation],
    track_title: &str,
    track_artist: &str,
    track_album: &str,
) -> Vec<(String, String, Color32)> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(PRESET_STATIONS.len() + dashboard_stations.len() + 5);

    if active_station_id != "user:onyourwave" {
        seen.insert("user:onyourwave".to_string());
        out.push((
            "user:onyourwave".to_string(),
            "Моя волна".to_string(),
            Color32::from_rgb(0xFF, 0xCC, 0x00),
        ));
    }

    // Core My Wave character modes (settings2 diversity) always pinned up front
    for (sid, name, col) in [
        ("wave:favorite", "Любимое", Color32::from_rgb(0xEC, 0x48, 0x99)),
        ("wave:discover", "Незнакомое", Color32::from_rgb(0x2D, 0xD4, 0xBF)),
        ("wave:popular", "Популярное", Color32::from_rgb(0xF5, 0x9E, 0x0B)),
    ] {
        if seen.insert(sid.to_string()) {
            out.push((sid.to_string(), name.to_string(), col));
        }
    }

    for st in dashboard_stations {
        let sid = st.station_id();
        if sid == "user:onyourwave" || !seen.insert(sid.clone()) {
            continue;
        }
        let col = st
            .color_hex
            .as_deref()
            .and_then(parse_hex_color)
            .unwrap_or(Color32::from_rgb(0xFF, 0xCC, 0x00));
        out.push((sid, st.name.clone(), col));
    }

    let cluster = infer_cluster(track_title, track_artist, track_album);
    let seed = format!("{track_title}{track_artist}")
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));

    // Collect matching cluster stations first, rotated subtly by track seed
    let mut matching: Vec<&PresetStation> = PRESET_STATIONS
        .iter()
        .filter(|p| p.cluster == cluster)
        .collect();
    if !matching.is_empty() {
        let rot = seed % matching.len();
        matching.rotate_left(rot);
    }
    for p in matching {
        let sid = p.station_id();
        if seen.insert(sid.clone()) {
            out.push((sid, p.name.to_string(), p.color32()));
        }
    }

    // Then append the rest of the catalog so all ~100 modes are scrollable
    for p in PRESET_STATIONS {
        let sid = p.station_id();
        if seen.insert(sid.clone()) {
            out.push((sid, p.name.to_string(), p.color32()));
        }
    }

    out
}

pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    let h = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_at_least_100_presets() {
        assert!(PRESET_STATIONS.len() >= 100);
    }

    #[test]
    fn infers_cluster_from_track_metadata() {
        assert_eq!(infer_cluster("Phonk Drift", "Kordhell", "Single"), "hiphop");
        assert_eq!(infer_cluster("Группа крови", "Кино", "Группа крови"), "rock");
        assert_eq!(infer_cluster("Midnight Techno", "DJ X", "Club"), "electronic");
        assert_eq!(infer_cluster("Rainy Piano", "Soft", "Sleep"), "chill");
    }

    #[test]
    fn resolves_wave_diversity_modes() {
        assert_eq!(resolve_wave_mode("wave:favorite"), ("user:onyourwave", Some("favorite")));
        assert_eq!(resolve_wave_mode("wave:discover"), ("user:onyourwave", Some("discover")));
        assert_eq!(resolve_wave_mode("wave:popular"), ("user:onyourwave", Some("popular")));
        assert_eq!(resolve_wave_mode("user:onyourwave"), ("user:onyourwave", Some("default")));
        assert_eq!(resolve_wave_mode("genre:phonk"), ("genre:phonk", None));
    }

    #[test]
    fn builds_ranked_list_without_duplicates() {
        let list = build_ranked_station_list("user:onyourwave", &[], "Phonk Drift", "Kordhell", "");
        assert!(list.len() >= 100);
        assert_eq!(list[0].0, "wave:favorite");
        assert_eq!(list[0].1, "Любимое");
        let mut set = std::collections::HashSet::new();
        for (sid, _, _) in &list {
            assert!(set.insert(sid.clone()), "duplicate station id: {sid}");
        }
    }
}
