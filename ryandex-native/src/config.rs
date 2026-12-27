use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    #[default]
    Graphite,
    Oled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub album: String,
    pub album_id: Option<String>,
    pub cover_uri: Option<String>,
    pub duration_ms: u64,
    #[serde(default)]
    pub local_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeConfig {
    pub token: Option<String>,
    pub volume: f32,
    #[serde(default = "default_eq")]
    pub eq_bands: [f32; 10],
    #[serde(default)]
    pub eq_enabled: bool,
    #[serde(default)]
    pub normalize_audio: bool,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default)]
    pub repeat_mode: RepeatMode,
    #[serde(default)]
    pub theme: AppTheme,
    #[serde(default)]
    pub discord_rpc: bool,
    #[serde(default)]
    pub audio_device: Option<String>,
    #[serde(default)]
    pub window_width: Option<f32>,
    #[serde(default)]
    pub window_height: Option<f32>,
    #[serde(default)]
    pub last_queue: Vec<HistoryEntry>,
    #[serde(default)]
    pub last_index: Option<usize>,
    #[serde(default)]
    pub recent_tracks: Vec<HistoryEntry>,
}

fn default_eq() -> [f32; 10] {
    [0.0; 10]
}

impl Default for NativeConfig {
    fn default() -> Self {
        Self {
            token: None,
            volume: 0.7,
            eq_bands: default_eq(),
            eq_enabled: false,
            normalize_audio: false,
            shuffle: false,
            repeat_mode: RepeatMode::Off,
            theme: AppTheme::Graphite,
            discord_rpc: true,
            audio_device: None,
            window_width: None,
            window_height: None,
            last_queue: Vec::new(),
            last_index: None,
            recent_tracks: Vec::new(),
        }
    }
}

impl NativeConfig {
    pub fn path() -> PathBuf {
        #[cfg(windows)]
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        #[cfg(not(windows))]
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("ryandex-native").join("config.json")
    }

    pub fn load() -> Self {
        if let Ok(raw) = fs::read_to_string(Self::path()) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn push_recent(&mut self, entry: HistoryEntry) {
        self.recent_tracks.retain(|e| e.id != entry.id);
        self.recent_tracks.insert(0, entry);
        if self.recent_tracks.len() > 50 {
            self.recent_tracks.truncate(50);
        }
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(p, json);
        }
    }
}
