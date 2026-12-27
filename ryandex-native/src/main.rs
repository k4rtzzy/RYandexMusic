#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod audio;
mod cache;
mod config;
mod discord;
mod icons;
mod lyrics;
mod media_keys;
mod smtc;
mod stations;
mod tray;
mod updater;

use api::{
    AccountInfo, AlbumItem, ArtistItem, DeviceCodeSession, DevicePollResult, PlaylistSummary,
    SearchResults, TrackItem, WaveBatch, WaveStation, YandexMusicClient, OAUTH_URL,
};
use audio::{AudioEngine, EQ_LABELS, EQ_PRESETS};
use cache::TrackCache;
use config::{AppTheme, HistoryEntry, NativeConfig, RepeatMode};
use discord::DiscordRpc;
use eframe::egui::{
    self, pos2, Align, Align2, Color32, ColorImage, CornerRadius, CursorIcon, FontId, Frame,
    Layout, Margin, Rect, RichText, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use icons::Icon;
use lyrics::LyricsData;
use media_keys::MediaKeyEvent;
use smtc::{SmtcAction, SmtcController};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};
use tray::{TrayAction, TrayController};
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

const ACCENT: Color32 = Color32::from_rgb(0xFF, 0xCC, 0x00);
const BG_ROOT: Color32 = Color32::from_rgb(0x11, 0x11, 0x14);
const BG_SIDEBAR: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0D);
const BG_BAR: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x11);
const BG_CARD: Color32 = Color32::from_rgb(0x18, 0x18, 0x1C);
const BG_HOVER: Color32 = Color32::from_rgb(0x22, 0x22, 0x28);
const HAIRLINE: Color32 = Color32::from_rgb(0x22, 0x22, 0x28);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF5);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xB4, 0xB4, 0xBE);
const TEXT_MUTED: Color32 = Color32::from_rgb(0x7E, 0x7E, 0x8A);
const MAX_COVER_TEXTURES: usize = 250;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tab {
    Wave,
    Lyrics,
    Queue,
    History,
    Search,
    Liked,
    Playlist(u64, String),
    Account,
}

enum WorkerEvent {
    AuthOk {
        client: YandexMusicClient,
        account: AccountInfo,
    },
    AuthErr(String),
    DeviceCodeReady(DeviceCodeSession),
    TracksLoaded {
        tab: Tab,
        tracks: Vec<TrackItem>,
    },
    SearchLoaded(SearchResults),
    UpdateCheckDone(updater::UpdateCheckResult),
    UpdateInstallStarted,
    UpdateInstallFailed(String),
    WaveLoaded {
        batch: WaveBatch,
        append: bool,
        autoplay: bool,
    },
    WaveStationsLoaded(Vec<WaveStation>),
    PlaylistsLoaded(Vec<PlaylistSummary>),
    PlaylistCreated(PlaylistSummary),
    PlaylistDeleted(u64),
    LikedIdsLoaded(HashSet<String>),
    LikeToggled {
        track_id: String,
        liked: bool,
    },
    AudioReady {
        track: TrackItem,
        bytes: Vec<u8>,
        from_cache: bool,
    },
    CoverLoaded {
        url: String,
        image: ColorImage,
        dominant: Color32,
    },
    LyricsLoaded {
        track_id: String,
        data: Option<LyricsData>,
    },
    Notice(String),
    StatusError(String),
}

struct NativeApp {
    cfg: NativeConfig,
    cache: TrackCache,
    client: Option<YandexMusicClient>,
    account: Option<AccountInfo>,
    token_input: String,
    auth_busy: bool,
    device_session: Option<DeviceCodeSession>,
    new_playlist_name: String,
    show_new_playlist: bool,

    active_tab: Tab,
    search_query: String,
    search_artists: Vec<ArtistItem>,
    search_albums: Vec<AlbumItem>,
    tracks: Vec<TrackItem>,
    playlists: Vec<PlaylistSummary>,
    liked_ids: HashSet<String>,

    // My Wave (Rotor) state
    wave_batch_id: Option<String>,
    wave_station_id: String,
    wave_station_name: String,
    wave_stations: Vec<WaveStation>,
    wave_pills_scroll_x: f32,
    wave_pills_target_x: f32,
    wave_pills_track_key: String,
    wave_pills_cache: Vec<(String, String, Color32)>,
    wave_active: bool,
    wave_loading: bool,

    // Settings helpers
    output_devices: Vec<String>,
    update_status: Option<(String, Option<String>)>,
    update_asset_url: Option<String>,
    update_downloading: bool,
    discord: DiscordRpc,

    // Album covers (bounded LRU) & extracted ambient colors
    covers: HashMap<String, TextureHandle>,
    cover_order: Vec<String>,
    cover_colors: HashMap<String, Color32>,
    covers_loading: HashSet<String>,
    ambient_color: Color32,
    bg_texture: Option<(Color32, TextureHandle)>,
    started_instant: Instant,

    // Synced lyrics cache (track_id -> Option<LyricsData>)
    lyrics_cache: HashMap<String, Option<LyricsData>>,
    lyrics_loading: HashSet<String>,
    last_lyric_idx: Option<usize>,

    // Playback queue & timing
    queue: Vec<TrackItem>,
    current_index: Option<usize>,
    current_track: Option<TrackItem>,
    track_started_at: Option<Instant>,
    paused_elapsed: Duration,
    loading_track: bool,

    audio: AudioEngine,
    last_nonzero_volume: f32,
    status_msg: Option<(String, bool)>,
    busy: bool,

    // Desktop integration (SMTC / GSMTC + tray + fallback media keys)
    tray: Option<TrayController>,
    smtc: Option<SmtcController>,
    smtc_init_attempted: bool,
    smtc_rx: Receiver<SmtcAction>,
    smtc_tx: Sender<SmtcAction>,
    last_smtc_sync: Instant,
    media_rx: Receiver<MediaKeyEvent>,
    media_fallback_started: bool,
    egui_ctx_ref: egui::Context,
    tray_menu_rx: Receiver<MenuEvent>,
    tray_click_rx: Receiver<TrayIconEvent>,
    window_hidden: bool,
    quitting: bool,

    tx: Sender<WorkerEvent>,
    rx: Receiver<WorkerEvent>,
}

#[cfg(windows)]
fn find_app_hwnd() -> isize {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
    let title: Vec<u16> = OsStr::new("RYandexMusic")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) as isize }
}

#[cfg(not(windows))]
fn find_app_hwnd() -> isize {
    0
}

#[cfg(windows)]
fn show_app_window(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    if hwnd == 0 {
        return;
    }
    unsafe {
        let _ = ShowWindow(hwnd as _, SW_SHOW);
        let _ = ShowWindow(hwnd as _, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd as _);
    }
}

#[cfg(not(windows))]
fn show_app_window(_hwnd: isize) {}

#[cfg(windows)]
fn hide_app_window(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    if hwnd == 0 {
        return;
    }
    unsafe {
        let _ = ShowWindow(hwnd as _, SW_HIDE);
    }
}

#[cfg(not(windows))]
fn hide_app_window(_hwnd: isize) {}

impl NativeApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx);

        let cfg = NativeConfig::load();
        let cache = TrackCache::default_location();
        let audio = AudioEngine::spawn(
            cfg.volume,
            cfg.eq_enabled,
            cfg.eq_bands,
            cfg.normalize_audio,
            cfg.audio_device.clone(),
        );
        let output_devices = audio::list_output_devices();
        let discord = DiscordRpc::spawn();
        let (tx, rx) = mpsc::channel();

        let (_unused_media_tx, media_rx) = mpsc::channel();
        let (smtc_tx, smtc_rx) = mpsc::channel();

        let (tray_menu_tx, tray_menu_rx) = mpsc::channel();
        let (tray_click_tx, tray_click_rx) = mpsc::channel();
        let ctx_menu = cc.egui_ctx.clone();
        let ctx_click = cc.egui_ctx.clone();
        let tray = TrayController::new().ok();
        MenuEvent::set_event_handler(Some(move |ev| {
            let _ = tray_menu_tx.send(ev);
            ctx_menu.request_repaint();
        }));
        TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = ev
            {
                let hwnd = find_app_hwnd();
                show_app_window(hwnd);
            }
            let _ = tray_click_tx.send(ev);
            ctx_click.request_repaint();
        }));

        let mut app = Self {
            token_input: cfg.token.clone().unwrap_or_default(),
            audio,
            last_nonzero_volume: if cfg.volume > 0.01 { cfg.volume } else { 0.5 },
            cache,
            cfg,
            client: None,
            account: None,
            auth_busy: false,
            device_session: None,
            new_playlist_name: String::new(),
            show_new_playlist: false,
            active_tab: Tab::Wave,
            search_query: String::new(),
            search_artists: Vec::new(),
            search_albums: Vec::new(),
            tracks: Vec::new(),
            playlists: Vec::new(),
            liked_ids: HashSet::new(),
            wave_batch_id: None,
            wave_station_id: "user:onyourwave".to_string(),
            wave_station_name: "Моя волна".to_string(),
            wave_stations: Vec::new(),
            wave_pills_scroll_x: 0.0,
            wave_pills_target_x: 0.0,
            wave_pills_track_key: String::new(),
            wave_pills_cache: Vec::new(),
            wave_active: false,
            wave_loading: false,
            output_devices,
            update_status: None,
            update_asset_url: None,
            update_downloading: false,
            discord,
            covers: HashMap::new(),
            cover_order: Vec::new(),
            cover_colors: HashMap::new(),
            covers_loading: HashSet::new(),
            ambient_color: Color32::from_rgb(0x28, 0x38, 0x95),
            bg_texture: None,
            started_instant: Instant::now(),
            lyrics_cache: HashMap::new(),
            lyrics_loading: HashSet::new(),
            last_lyric_idx: None,
            queue: Vec::new(),
            current_index: None,
            current_track: None,
            track_started_at: None,
            paused_elapsed: Duration::ZERO,
            loading_track: false,
            status_msg: None,
            busy: false,
            tray,
            smtc: None,
            smtc_init_attempted: false,
            smtc_rx,
            smtc_tx,
            last_smtc_sync: Instant::now(),
            media_rx,
            media_fallback_started: false,
            egui_ctx_ref: cc.egui_ctx.clone(),
            tray_menu_rx,
            tray_click_rx,
            window_hidden: false,
            quitting: false,
            tx,
            rx,
        };

        if let Some(tok) = app.cfg.token.clone() {
            if !tok.trim().is_empty() {
                app.start_login(tok);
            }
        }
        app
    }

    fn ensure_smtc(&mut self) {
        if self.smtc_init_attempted {
            return;
        }
        let hwnd = find_app_hwnd();
        #[cfg(windows)]
        if hwnd == 0 {
            return;
        }
        self.smtc_init_attempted = true;
        if let Some(ctrl) = SmtcController::new(hwnd, self.smtc_tx.clone()) {
            self.smtc = Some(ctrl);
        } else if !self.media_fallback_started {
            self.media_fallback_started = true;
            let (tx, rx) = mpsc::channel();
            let ctx = self.egui_ctx_ref.clone();
            let (inner_tx, inner_rx) = mpsc::channel();
            media_keys::spawn_media_key_listener(inner_tx);
            thread::spawn(move || {
                while let Ok(ev) = inner_rx.recv() {
                    let _ = tx.send(ev);
                    ctx.request_repaint();
                }
            });
            self.media_rx = rx;
        }
    }

    fn sync_smtc_metadata(&mut self) {
        let Some(ref mut smtc) = self.smtc else {
            return;
        };
        if let Some(ref t) = self.current_track {
            let album = (!t.album.is_empty()).then_some(t.album.as_str());
            let cover = t.cover_url("400x400");
            smtc.set_metadata(
                &t.title,
                &t.artists,
                album,
                cover.as_deref(),
                Duration::from_millis(t.duration_ms),
            );
        }
    }

    fn sync_smtc_playback(&mut self) {
        let elapsed = self.elapsed_duration();
        let snap = self.audio.snapshot();
        if let Some(ref mut smtc) = self.smtc {
            smtc.set_playback(snap.is_playing, snap.is_paused, elapsed);
        }
        self.last_smtc_sync = Instant::now();
    }

    fn insert_cover_lru(&mut self, url: String, tex: TextureHandle, dominant: Color32) {
        self.cover_order.retain(|u| u != &url);
        self.cover_order.push(url.clone());
        self.covers.insert(url.clone(), tex);
        self.cover_colors.insert(url, dominant);
        while self.cover_order.len() > MAX_COVER_TEXTURES {
            let oldest = self.cover_order.remove(0);
            self.covers.remove(&oldest);
            self.cover_colors.remove(&oldest);
        }
    }

    fn check_updates(&mut self) {
        self.update_status = Some(("Проверка...".to_string(), None));
        self.update_asset_url = None;
        self.update_downloading = false;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let res = updater::check_latest_release(env!("CARGO_PKG_VERSION"));
            let _ = tx.send(WorkerEvent::UpdateCheckDone(res));
        });
    }

    fn install_update(&mut self) {
        let Some(asset_url) = self.update_asset_url.clone() else {
            return;
        };
        if self.update_downloading {
            return;
        }
        self.update_downloading = true;
        self.update_status = Some(("Скачивание и установка обновления…".to_string(), None));
        let tx = self.tx.clone();
        thread::spawn(move || match updater::download_and_install_update(&asset_url) {
            Ok(()) => {
                let _ = tx.send(WorkerEvent::UpdateInstallStarted);
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::UpdateInstallFailed(e));
            }
        });
    }

    fn open_local_files(&mut self) {
        let Some(files) = rfd::FileDialog::new()
            .add_filter("Audio", &["mp3", "flac", "m4a", "wav", "ogg", "aac"])
            .pick_files()
        else {
            return;
        };
        let mut added = Vec::new();
        for path in files {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Локальный трек")
                .to_string();
            let full = path.to_string_lossy().to_string();
            added.push(TrackItem {
                id: format!("local:{full}"),
                title: stem,
                artists: "Локальный файл".to_string(),
                album: String::new(),
                album_id: None,
                cover_uri: None,
                duration_ms: 0,
                available: true,
                local_path: Some(full),
            });
        }
        if !added.is_empty() {
            self.play_from_list(added, 0, false);
        }
    }

    fn load_artist(&mut self, artist: ArtistItem) {
        let Some(client) = self.client.clone() else {
            return;
        };
        self.busy = true;
        let tab = Tab::Playlist(0, artist.name);
        self.active_tab = tab.clone();
        let tx = self.tx.clone();
        thread::spawn(move || match client.artist_tracks(&artist.id) {
            Ok(tracks) => {
                let _ = tx.send(WorkerEvent::TracksLoaded { tab, tracks });
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn load_album(&mut self, album: AlbumItem) {
        let Some(client) = self.client.clone() else {
            return;
        };
        self.busy = true;
        let tab = Tab::Playlist(0, album.title);
        self.active_tab = tab.clone();
        let tx = self.tx.clone();
        thread::spawn(move || match client.album_tracks(&album.id) {
            Ok(tracks) => {
                let _ = tx.send(WorkerEvent::TracksLoaded { tab, tracks });
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn sync_discord(&self) {
        if !self.cfg.discord_rpc {
            self.discord.clear();
            return;
        }
        let snap = self.audio.snapshot();
        if let Some(ref t) = self.current_track {
            self.discord.update(
                t.title.clone(),
                t.artists.clone(),
                t.cover_url("200x200"),
                t.duration_ms / 1000,
                self.elapsed_duration().as_secs(),
                snap.is_playing && !snap.is_paused,
            );
        } else {
            self.discord.clear();
        }
    }

    fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_msg = Some((msg.into(), is_error));
    }

    fn start_device_login(&mut self) {
        self.auth_busy = true;
        self.device_session = None;
        self.set_status("Запрос кода у ya.ru/device...", false);
        let tx = self.tx.clone();
        thread::spawn(move || match api::request_device_code() {
            Ok(session) => {
                let _ = open::that_detached(&session.verification_url);
                let _ = tx.send(WorkerEvent::DeviceCodeReady(session.clone()));
                let interval = Duration::from_secs(session.interval_sec);
                for _ in 0..90 {
                    thread::sleep(interval);
                    match api::poll_device_token(&session.device_code) {
                        DevicePollResult::Pending => continue,
                        DevicePollResult::Token(tok) => {
                            if let Ok(client) = YandexMusicClient::new(tok) {
                                match client.account_status() {
                                    Ok(account) => {
                                        let _ = tx.send(WorkerEvent::AuthOk { client, account });
                                    }
                                    Err(e) => {
                                        let _ = tx.send(WorkerEvent::AuthErr(e));
                                    }
                                }
                            }
                            return;
                        }
                        DevicePollResult::Error(e) => {
                            let _ = tx.send(WorkerEvent::AuthErr(format!("Вход по коду: {e}")));
                            return;
                        }
                    }
                }
                let _ = tx.send(WorkerEvent::AuthErr("Время ожидания кода истекло".to_string()));
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::AuthErr(e));
            }
        });
    }

    fn create_playlist(&mut self, title: String) {
        let title = title.trim().to_string();
        if title.is_empty() {
            return;
        }
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        let tx = self.tx.clone();
        thread::spawn(move || match client.create_playlist(acc.uid, &title) {
            Ok(pl) => {
                let _ = tx.send(WorkerEvent::PlaylistCreated(pl));
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn delete_playlist(&self, kind: u64) {
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        let tx = self.tx.clone();
        thread::spawn(move || match client.delete_playlist(acc.uid, kind) {
            Ok(()) => {
                let _ = tx.send(WorkerEvent::PlaylistDeleted(kind));
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn add_track_to_playlist(&self, kind: u64, track: &TrackItem) {
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        let tid = track.id.clone();
        let aid = track.album_id.clone();
        let title = track.title.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            match client.add_track_to_playlist(acc.uid, kind, &tid, aid.as_deref()) {
                Ok(()) => {
                    let _ = tx.send(WorkerEvent::Notice(format!("Добавлено в плейлист: {title}")));
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::StatusError(e));
                }
            }
        });
    }

    fn start_login(&mut self, token: String) {
        let client = match YandexMusicClient::new(token) {
            Ok(c) => c,
            Err(e) => {
                self.set_status(e, true);
                return;
            }
        };
        self.auth_busy = true;
        self.set_status("Проверка токена...", false);
        let tx = self.tx.clone();
        thread::spawn(move || match client.account_status() {
            Ok(account) => {
                let _ = tx.send(WorkerEvent::AuthOk { client, account });
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::AuthErr(e));
            }
        });
    }

    fn logout(&mut self) {
        self.audio.stop();
        self.client = None;
        self.account = None;
        self.cfg.token = None;
        self.cfg.save();
        self.token_input.clear();
        self.tracks.clear();
        self.playlists.clear();
        self.liked_ids.clear();
        self.queue.clear();
        self.covers.clear();
        self.cover_order.clear();
        self.cover_colors.clear();
        self.covers_loading.clear();
        self.current_track = None;
        self.current_index = None;
        self.wave_active = false;
        self.wave_batch_id = None;
        self.set_status("Вы вышли из аккаунта", false);
    }

    fn load_playlists(&self) {
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        let tx = self.tx.clone();
        thread::spawn(move || match client.user_playlists(acc.uid) {
            Ok(list) => {
                let _ = tx.send(WorkerEvent::PlaylistsLoaded(list));
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn preload_liked_ids(&self) {
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        let tx = self.tx.clone();
        thread::spawn(move || {
            if let Ok(ids) = client.liked_track_ids(acc.uid) {
                let set: HashSet<String> = ids.into_iter().collect();
                let _ = tx.send(WorkerEvent::LikedIdsLoaded(set));
            }
        });
    }

    fn load_wave_stations(&self) {
        let Some(client) = self.client.clone() else {
            return;
        };
        let tx = self.tx.clone();
        thread::spawn(move || {
            if let Ok(stations) = client.rotor_dashboard() {
                let _ = tx.send(WorkerEvent::WaveStationsLoaded(stations));
            }
        });
    }

    fn load_wave(&mut self, append: bool, autoplay: bool) {
        let Some(client) = self.client.clone() else {
            return;
        };
        if self.wave_loading && append {
            return;
        }
        self.wave_loading = true;
        if !append {
            self.active_tab = Tab::Wave;
            self.busy = true;
        }
        let station_id = self.wave_station_id.clone();
        let last_id = if append {
            self.queue.last().map(|t| t.id.clone())
        } else {
            None
        };
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (real_station, diversity) = stations::resolve_wave_mode(&station_id);
            let real_station = real_station.to_string();
            if !append {
                if let Some(div) = diversity {
                    let _ = client.set_wave_settings("all", div, "any");
                }
            }
            match client.wave_tracks_for_station(&real_station, last_id.as_deref()) {
                Ok(batch) => {
                    if !append && !batch.batch_id.is_empty() {
                        client.wave_feedback(&real_station, "radioStarted", &batch.batch_id, None, 0.0);
                    }
                    let _ = tx.send(WorkerEvent::WaveLoaded {
                        batch,
                        append,
                        autoplay,
                    });
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::StatusError(format!("Моя волна: {e}")));
                }
            }
        });
    }

    fn load_liked(&mut self) {
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        self.busy = true;
        self.active_tab = Tab::Liked;
        let tx = self.tx.clone();
        thread::spawn(move || match client.liked_tracks(acc.uid) {
            Ok(tracks) => {
                let ids: HashSet<String> = tracks.iter().map(|t| t.id.clone()).collect();
                let _ = tx.send(WorkerEvent::LikedIdsLoaded(ids));
                let _ = tx.send(WorkerEvent::TracksLoaded {
                    tab: Tab::Liked,
                    tracks,
                });
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn load_playlist(&mut self, kind: u64, title: String) {
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        self.busy = true;
        let tab = Tab::Playlist(kind, title);
        self.active_tab = tab.clone();
        let tx = self.tx.clone();
        thread::spawn(move || match client.playlist_tracks(acc.uid, kind) {
            Ok(tracks) => {
                let _ = tx.send(WorkerEvent::TracksLoaded { tab, tracks });
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn run_search(&mut self) {
        let Some(client) = self.client.clone() else {
            return;
        };
        let q = self.search_query.trim().to_string();
        if q.is_empty() {
            return;
        }
        self.busy = true;
        self.active_tab = Tab::Search;
        let tx = self.tx.clone();
        thread::spawn(move || match client.search_all(&q) {
            Ok(res) => {
                let _ = tx.send(WorkerEvent::SearchLoaded(res));
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn toggle_like(&self, track_id: String) {
        let (Some(client), Some(acc)) = (self.client.clone(), self.account.clone()) else {
            return;
        };
        let next_like = !self.liked_ids.contains(&track_id);
        let tx = self.tx.clone();
        thread::spawn(move || match client.set_like(acc.uid, &track_id, next_like) {
            Ok(()) => {
                let _ = tx.send(WorkerEvent::LikeToggled {
                    track_id,
                    liked: next_like,
                });
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::StatusError(e));
            }
        });
    }

    fn ensure_cover(&mut self, url: &str) {
        if self.covers.contains_key(url) || self.covers_loading.contains(url) {
            return;
        }
        let Some(client) = self.client.clone() else {
            return;
        };
        self.covers_loading.insert(url.to_string());
        let url_owned = url.to_string();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let Ok(bytes) = client.download_cover_bytes(&url_owned) else {
                return;
            };
            let Ok(img) = image::load_from_memory(&bytes) else {
                return;
            };
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            let dominant = extract_ambient_color(&color_img);
            let _ = tx.send(WorkerEvent::CoverLoaded {
                url: url_owned,
                image: color_img,
                dominant,
            });
        });
    }

    fn ensure_lyrics(&mut self, track: &TrackItem) {
        if self.lyrics_cache.contains_key(&track.id) || self.lyrics_loading.contains(&track.id) {
            return;
        }
        let Some(client) = self.client.clone() else {
            return;
        };
        let t = track.clone();
        self.lyrics_loading.insert(t.id.clone());
        let tx = self.tx.clone();
        thread::spawn(move || {
            // 1. Try LRCLIB first for true time-synced LRC (even when Yandex has no lyrics)
            let mut found = lyrics::fetch_lrclib(&t.artists, &t.title, t.duration_ms);
            // 2. Fallback to Yandex Music plain text lyrics if LRCLIB returned nothing
            if found.is_none() {
                if let Some(plain) = client.yandex_plain_lyrics(&t.id) {
                    let lines = lyrics::plain_to_lines(&plain);
                    if !lines.is_empty() {
                        found = Some(LyricsData {
                            lines,
                            synced: false,
                            source: "Яндекс • текст".to_string(),
                        });
                    }
                }
            }
            let _ = tx.send(WorkerEvent::LyricsLoaded {
                track_id: t.id,
                data: found,
            });
        });
    }

    fn report_wave_feedback(&self, event_type: &str, track: Option<&TrackItem>, played_sec: f32) {
        if !self.wave_active {
            return;
        }
        let (Some(client), Some(batch_id)) = (self.client.clone(), self.wave_batch_id.clone()) else {
            return;
        };
        let station_id = self.wave_station_id.clone();
        let track_owned = track.cloned();
        let ev = event_type.to_string();
        thread::spawn(move || {
            let (real_station, _) = stations::resolve_wave_mode(&station_id);
            client.wave_feedback(real_station, &ev, &batch_id, track_owned.as_ref(), played_sec);
        });
    }

    fn play_from_list(&mut self, list: Vec<TrackItem>, index: usize, is_wave: bool) {
        if index >= list.len() {
            return;
        }
        self.wave_active = is_wave;
        self.queue = list;
        self.play_queue_index(index);
    }

    fn play_queue_index(&mut self, index: usize) {
        let Some(client) = self.client.clone() else {
            return;
        };
        let Some(track) = self.queue.get(index).cloned() else {
            return;
        };
        if !track.available {
            self.set_status("Трек недоступен", true);
            return;
        }

        if self.wave_active && index + 3 >= self.queue.len() {
            self.load_wave(true, false);
        }

        self.current_index = Some(index);
        self.current_track = Some(track.clone());
        self.loading_track = true;
        self.paused_elapsed = Duration::ZERO;
        self.track_started_at = None;
        self.last_lyric_idx = None;
        self.ensure_lyrics(&track);

        if let Some(cover) = track.cover_url("400x400") {
            if let Some(&col) = self.cover_colors.get(&cover) {
                self.ambient_color = col;
            }
            self.ensure_cover(&cover);
        }

        let cache = self.cache.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            if let Some(ref lp) = track.local_path {
                match std::fs::read(lp) {
                    Ok(bytes) => {
                        let _ = tx.send(WorkerEvent::AudioReady {
                            track,
                            bytes,
                            from_cache: true,
                        });
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::StatusError(format!("Локальный файл: {e}")));
                    }
                }
                return;
            }
            if let Some(cached) = cache.get(&track.id) {
                let _ = tx.send(WorkerEvent::AudioReady {
                    track,
                    bytes: cached,
                    from_cache: true,
                });
                return;
            }
            let result = client
                .resolve_audio_url(&track.id)
                .and_then(|url| client.download_audio_bytes(&url));
            match result {
                Ok(bytes) => {
                    cache.put(&track.id, &bytes);
                    let _ = tx.send(WorkerEvent::AudioReady {
                        track,
                        bytes,
                        from_cache: false,
                    });
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::StatusError(format!("{}: {e}", track.title)));
                }
            }
        });
    }

    fn toggle_play_pause(&mut self) {
        let snap = self.audio.snapshot();
        if snap.is_playing {
            if snap.is_paused {
                self.track_started_at = Some(Instant::now());
            } else if let Some(s) = self.track_started_at.take() {
                self.paused_elapsed += s.elapsed();
            }
            self.audio.toggle_pause();
            if let Some(ref t) = self.tray {
                t.set_playing(snap.is_paused);
            }
        } else if let Some(idx) = self.current_index {
            self.play_queue_index(idx);
        } else if !self.queue.is_empty() {
            self.play_queue_index(0);
        } else if !self.tracks.is_empty() {
            let list = self.tracks.clone();
            self.play_from_list(list, 0, self.active_tab == Tab::Wave);
        }
    }

    fn play_next(&mut self, skipped: bool) {
        if skipped && self.wave_active {
            let played = self.elapsed_duration().as_secs_f32();
            let cur = self.current_track.clone();
            self.report_wave_feedback("skip", cur.as_ref(), played);
        }
        if self.queue.is_empty() {
            return;
        }
        if !skipped && self.cfg.repeat_mode == RepeatMode::One {
            if let Some(idx) = self.current_index {
                self.play_queue_index(idx);
                return;
            }
        }
        if self.cfg.shuffle && self.queue.len() > 1 {
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos() as usize)
                .unwrap_or(1);
            let cur = self.current_index.unwrap_or(0);
            let mut next = seed % self.queue.len();
            if next == cur {
                next = (next + 1) % self.queue.len();
            }
            self.play_queue_index(next);
            return;
        }
        let next = self.current_index.map(|i| i + 1).unwrap_or(0);
        if next < self.queue.len() {
            self.play_queue_index(next);
        } else if self.wave_active {
            self.load_wave(true, false);
        } else if self.cfg.repeat_mode == RepeatMode::All {
            self.play_queue_index(0);
        } else {
            self.audio.stop();
            self.sync_discord();
        }
    }

    fn play_prev(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        if self.elapsed_duration().as_secs() > 4 {
            self.seek_to(Duration::ZERO);
            return;
        }
        if let Some(i) = self.current_index {
            self.play_queue_index(i.saturating_sub(1));
        }
    }

    fn seek_to(&mut self, pos: Duration) {
        self.audio.seek(pos);
        self.paused_elapsed = pos;
        let snap = self.audio.snapshot();
        if snap.is_playing && !snap.is_paused {
            self.track_started_at = Some(Instant::now());
        } else {
            self.track_started_at = None;
        }
    }

    #[cfg_attr(windows, allow(unused_variables))]
    fn toggle_window_visibility(&mut self, ctx: &egui::Context) {
        self.window_hidden = !self.window_hidden;
        #[cfg(windows)]
        {
            let hwnd = find_app_hwnd();
            if self.window_hidden {
                hide_app_window(hwnd);
            } else {
                show_app_window(hwnd);
            }
        }
        #[cfg(not(windows))]
        {
            if self.window_hidden {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "linux")]
        if self.tray.is_some() {
            while gtk::events_pending() {
                gtk::main_iteration_do(false);
            }
        }
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                WorkerEvent::AuthOk { client, account } => {
                    self.auth_busy = false;
                    self.device_session = None;
                    self.cfg.token = Some(client.token().to_string());
                    self.cfg.save();
                    self.client = Some(client);
                    self.account = Some(account);
                    self.status_msg = None;
                    self.load_playlists();
                    self.preload_liked_ids();
                    self.load_wave_stations();
                    self.load_wave(false, false);
                }
                WorkerEvent::AuthErr(e) => {
                    self.auth_busy = false;
                    self.device_session = None;
                    self.set_status(format!("Ошибка входа: {e}"), true);
                }
                WorkerEvent::DeviceCodeReady(session) => {
                    self.auth_busy = false;
                    self.device_session = Some(session);
                    self.set_status("Откройте ya.ru/device и введите код", false);
                }
                WorkerEvent::PlaylistCreated(pl) => {
                    self.playlists.insert(0, pl);
                    self.show_new_playlist = false;
                    self.new_playlist_name.clear();
                    self.set_status("Плейлист создан", false);
                }
                WorkerEvent::PlaylistDeleted(kind) => {
                    self.playlists.retain(|p| p.kind != kind);
                    if matches!(self.active_tab, Tab::Playlist(k, _) if k == kind) {
                        self.active_tab = Tab::Liked;
                        self.load_liked();
                    }
                    self.set_status("Плейлист удалён", false);
                }
                WorkerEvent::Notice(msg) => {
                    self.set_status(msg, false);
                }
                WorkerEvent::TracksLoaded { tab, tracks } => {
                    self.busy = false;
                    if self.active_tab == tab {
                        self.tracks = tracks;
                    }
                }
                WorkerEvent::SearchLoaded(res) => {
                    self.busy = false;
                    if self.active_tab == Tab::Search {
                        self.search_artists = res.artists;
                        self.search_albums = res.albums;
                        self.tracks = res.tracks;
                    }
                }
                WorkerEvent::UpdateCheckDone(res) => {
                    self.update_downloading = false;
                    self.update_status = Some(match res {
                        updater::UpdateCheckResult::UpToDate(tag) => {
                            self.update_asset_url = None;
                            (format!("Установлена последняя версия ({tag})"), None)
                        }
                        updater::UpdateCheckResult::UpdateAvailable {
                            tag,
                            url,
                            asset_url,
                        } => {
                            self.update_asset_url = asset_url;
                            (format!("Доступно обновление {tag}"), Some(url))
                        }
                        updater::UpdateCheckResult::Error(e) => {
                            self.update_asset_url = None;
                            (format!("Не удалось проверить: {e}"), None)
                        }
                    });
                }
                WorkerEvent::UpdateInstallStarted => {
                    self.quitting = true;
                    std::process::exit(0);
                }
                WorkerEvent::UpdateInstallFailed(e) => {
                    self.update_downloading = false;
                    self.update_status = Some((format!("Ошибка обновления: {e}"), None));
                }
                WorkerEvent::WaveLoaded {
                    batch,
                    append,
                    autoplay,
                } => {
                    self.busy = false;
                    self.wave_loading = false;
                    self.wave_batch_id = Some(batch.batch_id);
                    if append {
                        let existing: HashSet<String> =
                            self.queue.iter().map(|t| t.id.clone()).collect();
                        let fresh: Vec<TrackItem> = batch
                            .tracks
                            .into_iter()
                            .filter(|t| !existing.contains(&t.id))
                            .collect();
                        self.queue.extend(fresh);
                    } else {
                        self.wave_active = true;
                        let was_empty = self.current_track.is_none();
                        if self.active_tab == Tab::Wave {
                            self.tracks = batch.tracks.clone();
                        }
                        if !batch.tracks.is_empty() && (autoplay || was_empty || !self.queue.is_empty()) {
                            self.queue = batch.tracks;
                            self.current_index = Some(0);
                            if autoplay {
                                self.play_queue_index(0);
                            } else if was_empty {
                                let first = self.queue[0].clone();
                                if let Some(url) = first.cover_url("400x400") {
                                    self.ensure_cover(&url);
                                }
                                self.current_track = Some(first);
                            }
                        }
                    }
                }
                WorkerEvent::WaveStationsLoaded(stations) => {
                    self.wave_stations = stations;
                }
                WorkerEvent::PlaylistsLoaded(list) => {
                    self.playlists = list;
                }
                WorkerEvent::LikedIdsLoaded(ids) => {
                    self.liked_ids = ids;
                }
                WorkerEvent::LikeToggled { track_id, liked } => {
                    if liked {
                        self.liked_ids.insert(track_id);
                    } else {
                        self.liked_ids.remove(&track_id);
                    }
                }
                WorkerEvent::AudioReady {
                    track,
                    bytes,
                    from_cache,
                } => {
                    self.loading_track = false;
                    self.audio.play_bytes(bytes);
                    self.paused_elapsed = Duration::ZERO;
                    self.track_started_at = Some(Instant::now());
                    if let Some(ref t) = self.tray {
                        t.set_playing(true);
                    }
                    self.report_wave_feedback("trackStarted", Some(&track), 0.0);
                    self.cfg.push_recent(HistoryEntry {
                        id: track.id.clone(),
                        title: track.title.clone(),
                        artists: track.artists.clone(),
                        album: track.album.clone(),
                        album_id: track.album_id.clone(),
                        cover_uri: track.cover_uri.clone(),
                        duration_ms: track.duration_ms,
                        local_path: track.local_path.clone(),
                    });
                    self.cfg.last_queue = self
                        .queue
                        .iter()
                        .take(40)
                        .map(|q| HistoryEntry {
                            id: q.id.clone(),
                            title: q.title.clone(),
                            artists: q.artists.clone(),
                            album: q.album.clone(),
                            album_id: q.album_id.clone(),
                            cover_uri: q.cover_uri.clone(),
                            duration_ms: q.duration_ms,
                            local_path: q.local_path.clone(),
                        })
                        .collect();
                    self.cfg.last_index = self.current_index;
                    self.cfg.save();
                    self.sync_smtc_metadata();
                    self.sync_smtc_playback();
                    self.sync_discord();
                    let tag = if from_cache { "кэш" } else { "поток" };
                    self.set_status(format!("{tag} • {} — {}", track.artists, track.title), false);
                }
                WorkerEvent::CoverLoaded {
                    url,
                    image,
                    dominant,
                } => {
                    self.covers_loading.remove(&url);
                    let tex = ctx.load_texture(&url, image, TextureOptions::LINEAR);
                    self.insert_cover_lru(url.clone(), tex, dominant);
                    if let Some(cur_url) = self
                        .current_track
                        .as_ref()
                        .and_then(|t| t.cover_url("400x400"))
                    {
                        if cur_url == url {
                            self.ambient_color = dominant;
                        }
                    }
                }
                WorkerEvent::LyricsLoaded { track_id, data } => {
                    self.lyrics_loading.remove(&track_id);
                    self.lyrics_cache.insert(track_id, data);
                }
                WorkerEvent::StatusError(e) => {
                    self.busy = false;
                    self.wave_loading = false;
                    self.loading_track = false;
                    self.set_status(e, true);
                }
            }
        }

        while let Ok(action) = self.smtc_rx.try_recv() {
            match action {
                SmtcAction::Play => {
                    let s = self.audio.snapshot();
                    if !s.is_playing || s.is_paused {
                        self.toggle_play_pause();
                    }
                }
                SmtcAction::Pause => {
                    let s = self.audio.snapshot();
                    if s.is_playing && !s.is_paused {
                        self.toggle_play_pause();
                    }
                }
                SmtcAction::Toggle => self.toggle_play_pause(),
                SmtcAction::Next => self.play_next(true),
                SmtcAction::Previous => self.play_prev(),
                SmtcAction::Stop => {
                    self.audio.stop();
                    if let Some(ref t) = self.tray {
                        t.set_playing(false);
                    }
                    self.sync_smtc_playback();
                }
                SmtcAction::SetPosition(pos) => {
                    self.seek_to(pos);
                    self.sync_smtc_playback();
                }
            }
        }

        while let Ok(mk) = self.media_rx.try_recv() {
            match mk {
                MediaKeyEvent::PlayPause => self.toggle_play_pause(),
                MediaKeyEvent::Next => self.play_next(true),
                MediaKeyEvent::Previous => self.play_prev(),
                MediaKeyEvent::Stop => {
                    self.audio.stop();
                    if let Some(ref t) = self.tray {
                        t.set_playing(false);
                    }
                }
            }
        }

        while let Ok(ev) = self.tray_menu_rx.try_recv() {
            let action = self.tray.as_ref().and_then(|t| t.resolve(ev.id()));
            match action {
                Some(TrayAction::ToggleWindow) => self.toggle_window_visibility(ctx),
                Some(TrayAction::PlayPause) => self.toggle_play_pause(),
                Some(TrayAction::Previous) => self.play_prev(),
                Some(TrayAction::Next) => self.play_next(true),
                Some(TrayAction::Quit) => {
                    self.quitting = true;
                    self.audio.stop();
                    std::process::exit(0);
                }
                None => {}
            }
        }

        while let Ok(ev) = self.tray_click_rx.try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = ev
            {
                self.window_hidden = false;
                #[cfg(windows)]
                show_app_window(find_app_hwnd());
                #[cfg(not(windows))]
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
        }

        let snap = self.audio.snapshot();
        if let Some(err) = snap.error {
            self.set_status(err, true);
        }
        if snap.finished {
            self.audio.clear_finished();
            let cur = self.current_track.clone();
            let played = cur
                .as_ref()
                .map(|t| t.duration_ms as f32 / 1000.0)
                .unwrap_or(0.0);
            self.report_wave_feedback("trackFinished", cur.as_ref(), played);
            self.track_started_at = None;
            self.paused_elapsed = Duration::ZERO;
            self.play_next(false);
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                self.cfg.window_width = Some(outer.width());
                self.cfg.window_height = Some(outer.height());
                self.cfg.save();
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.window_hidden = true;
            // Minimize instead of SW_HIDE so Win32/eframe keeps pumping tray & media-key events cleanly
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
    }

    fn elapsed_duration(&self) -> Duration {
        let snap = self.audio.snapshot();
        if snap.is_paused || !snap.is_playing {
            self.paused_elapsed
        } else if let Some(started) = self.track_started_at {
            self.paused_elapsed + started.elapsed()
        } else {
            self.paused_elapsed
        }
    }

    fn draw_ambient_glow(&mut self, ctx: &egui::Context, ui: &egui::Ui, rect: Rect, intensity: f32) {
        let base = self.ambient_color;
        let need_rebuild = match &self.bg_texture {
            Some((c, _)) => *c != base,
            None => true,
        };
        if need_rebuild {
            let tex = build_smooth_bg_texture(ctx, base);
            self.bg_texture = Some((base, tex));
        }
        if let Some((_, ref tex)) = self.bg_texture {
            let tint = Color32::from_rgba_unmultiplied(
                255,
                255,
                255,
                (intensity.clamp(0.0, 1.0) * 255.0) as u8,
            );
            ui.painter().image(
                tex.id(),
                rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                tint,
            );
        }
    }

    fn draw_login(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_ROOT))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                self.draw_ambient_glow(ctx, ui, rect, 0.75);
                ui.vertical_centered(|ui| {
                    ui.add_space(130.0);
                    ui.label(
                        RichText::new("Яндекс Музыка")
                            .size(38.0)
                            .strong()
                            .color(ACCENT),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Нативный клиент на Rust")
                            .size(14.0)
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(32.0);

                    Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(20, 20, 26, 230))
                        .corner_radius(CornerRadius::same(16))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x2B, 0x2B, 0x35)))
                        .inner_margin(Margin::same(28))
                        .show(ui, |ui| {
                            ui.set_max_width(480.0);
                            ui.label(RichText::new("Вход").size(18.0).strong().color(TEXT_PRIMARY));
                            ui.add_space(6.0);
                            if let Some(ref ds) = self.device_session {
                                ui.label(
                                    RichText::new("Введите этот код на ya.ru/device:")
                                        .size(12.5)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(&ds.user_code)
                                        .size(34.0)
                                        .strong()
                                        .color(ACCENT),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("Ожидаем подтверждения в браузере...")
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(12.0);
                            } else {
                                let dev_btn = egui::Button::new(
                                    RichText::new("Войти по коду (ya.ru/device)")
                                        .color(Color32::BLACK)
                                        .strong()
                                        .size(14.0),
                                )
                                .fill(ACCENT)
                                .corner_radius(CornerRadius::same(20))
                                .min_size(Vec2::new(260.0, 40.0));
                                if ui.add_enabled(!self.auth_busy, dev_btn).clicked() {
                                    self.start_device_login();
                                }
                                ui.add_space(14.0);
                                ui.separator();
                                ui.add_space(10.0);
                            }
                            ui.label(
                                RichText::new("Или вставьте OAuth-токен / ссылку с #access_token=...")
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                            );
                            ui.add_space(8.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.token_input)
                                    .password(true)
                                    .hint_text("https://music.yandex.ru/#access_token=...")
                                    .desired_width(430.0)
                                    .margin(Margin::symmetric(12, 10)),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let btn = egui::Button::new(
                                    RichText::new(if self.auth_busy { "Вход..." } else { "Войти по токену" })
                                        .color(TEXT_PRIMARY)
                                        .size(13.0),
                                )
                                .fill(BG_HOVER)
                                .corner_radius(CornerRadius::same(20))
                                .min_size(Vec2::new(140.0, 34.0));
                                if ui.add_enabled(!self.auth_busy, btn).clicked() {
                                    let tok = self.token_input.clone();
                                    self.start_login(tok);
                                }
                                ui.add_space(8.0);
                                let link_btn = egui::Button::new(
                                    RichText::new("Получить токен").color(TEXT_SECONDARY).size(13.0),
                                )
                                .fill(BG_CARD)
                                .corner_radius(CornerRadius::same(20))
                                .min_size(Vec2::new(130.0, 34.0));
                                if ui.add(link_btn).clicked() {
                                    let _ = open::that_detached(OAUTH_URL);
                                }
                            });
                            if let Some((ref msg, is_err)) = self.status_msg {
                                ui.add_space(12.0);
                                ui.label(RichText::new(msg).size(12.5).color(if is_err {
                                    Color32::from_rgb(0xFF, 0x6B, 0x6B)
                                } else {
                                    TEXT_MUTED
                                }));
                            }
                        });
                });
            });
    }

    fn draw_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(240.0)
            .frame(
                Frame::new()
                    .fill(self.bg_sidebar())
                    .inner_margin(Margin::symmetric(16, 20)),
            )
            .show(ctx, |ui| {
                // Single subtle right divider line (no white border around window edges)
                let side_rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        pos2(side_rect.right() + 15.5, side_rect.top() - 20.0),
                        pos2(side_rect.right() + 15.5, side_rect.bottom() + 20.0),
                    ],
                    Stroke::new(1.0_f32, HAIRLINE),
                );
                // Clean wordmark without decorative square or emoji
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("RYandexMusic")
                            .size(16.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                });
                ui.add_space(24.0);

                let nav_row = |ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool| -> bool {
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(208.0, 36.0), Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if selected {
                        ui.painter().rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(0x1C, 0x1C, 0x22));
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(8),
                            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 16)),
                            egui::StrokeKind::Inside,
                        );
                    } else if resp.hovered() {
                        ui.painter().rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(0x15, 0x15, 0x19));
                    }

                    let icon_rect = Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(16.0));
                    let icon_col = if selected {
                        ACCENT
                    } else if resp.hovered() {
                        TEXT_PRIMARY
                    } else {
                        TEXT_MUTED
                    };
                    icons::paint(ui.painter(), icon_rect, icon, icon_col);

                    let text_col = if selected {
                        TEXT_PRIMARY
                    } else if resp.hovered() {
                        TEXT_PRIMARY
                    } else {
                        TEXT_SECONDARY
                    };
                    ui.painter().text(
                        pos2(rect.left() + 38.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(13.5),
                        text_col,
                    );
                    resp.clicked()
                };

                if nav_row(ui, Icon::Search, "Поиск", self.active_tab == Tab::Search) {
                    self.active_tab = Tab::Search;
                }
                ui.add_space(4.0);
                if nav_row(ui, Icon::Wave, "Моя волна", self.active_tab == Tab::Wave) {
                    self.active_tab = Tab::Wave;
                    if self.tracks.is_empty() && !self.wave_loading {
                        self.load_wave(false, false);
                    }
                }
                ui.add_space(4.0);
                if nav_row(ui, Icon::Heart, "Коллекция", self.active_tab == Tab::Liked) {
                    self.load_liked();
                }
                ui.add_space(4.0);
                if nav_row(ui, Icon::Shuffle, "Недавно", self.active_tab == Tab::History) {
                    self.active_tab = Tab::History;
                }

                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(RichText::new("Плейлисты").size(12.0).color(TEXT_MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("+").clicked() {
                            self.show_new_playlist = !self.show_new_playlist;
                        }
                    });
                });
                if self.show_new_playlist {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.new_playlist_name)
                                .hint_text("Название...")
                                .desired_width(150.0),
                        );
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.small_button("OK").clicked() || enter {
                            let name = self.new_playlist_name.clone();
                            self.create_playlist(name);
                        }
                    });
                }
                ui.add_space(8.0);

                let playlists = self.playlists.clone();
                let list_h = (ui.available_height() - 68.0).max(60.0);
                egui::ScrollArea::vertical()
                    .max_height(list_h)
                    .show(ui, |ui| {
                        for pl in playlists {
                            let selected =
                                matches!(self.active_tab, Tab::Playlist(k, _) if k == pl.kind);
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(208.0, 32.0), Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if selected || resp.hovered() {
                                ui.painter().rect_filled(
                                    rect,
                                    CornerRadius::same(8),
                                    if selected {
                                        Color32::from_rgb(0x1C, 0x1C, 0x22)
                                    } else {
                                        Color32::from_rgb(0x15, 0x15, 0x19)
                                    },
                                );
                            }
                            ui.painter().text(
                                pos2(rect.left() + 10.0, rect.center().y),
                                Align2::LEFT_CENTER,
                                truncate_chars(&pl.title, 20),
                                FontId::proportional(13.0),
                                if selected { TEXT_PRIMARY } else { TEXT_SECONDARY },
                            );
                            ui.painter().text(
                                pos2(rect.right() - 10.0, rect.center().y),
                                Align2::RIGHT_CENTER,
                                pl.track_count.to_string(),
                                FontId::proportional(11.5),
                                TEXT_MUTED,
                            );
                            if resp.clicked() {
                                self.load_playlist(pl.kind, pl.title);
                            }
                            ui.add_space(2.0);
                        }
                    });

                // Pinned account row with quiet hairline above
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    if let Some(acc) = self.account.clone() {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(208.0, 48.0), Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if self.active_tab == Tab::Account || resp.hovered() {
                            ui.painter().rect_filled(rect, CornerRadius::same(10), BG_CARD);
                        }
                        let avatar_c = pos2(rect.left() + 20.0, rect.center().y);
                        ui.painter().circle_filled(avatar_c, 15.0, BG_HOVER);
                        ui.painter().circle_stroke(
                            avatar_c,
                            15.0,
                            Stroke::new(1.0_f32, HAIRLINE),
                        );
                        let initial = acc
                            .display_name
                            .chars()
                            .next()
                            .unwrap_or('U')
                            .to_uppercase()
                            .to_string();
                        ui.painter().text(
                            avatar_c,
                            Align2::CENTER_CENTER,
                            initial,
                            FontId::proportional(13.0),
                            TEXT_PRIMARY,
                        );
                        ui.painter().text(
                            pos2(rect.left() + 44.0, rect.center().y - 7.0),
                            Align2::LEFT_CENTER,
                            truncate_chars(&acc.display_name, 16),
                            FontId::proportional(13.0),
                            TEXT_PRIMARY,
                        );
                        let badge = if acc.has_plus { "Плюс" } else { "Профиль" };
                        let badge_col = if acc.has_plus {
                            Color32::from_rgb(0xA9, 0x8F, 0xE8)
                        } else {
                            TEXT_MUTED
                        };
                        ui.painter().text(
                            pos2(rect.left() + 44.0, rect.center().y + 8.0),
                            Align2::LEFT_CENTER,
                            badge,
                            FontId::proportional(11.0),
                            badge_col,
                        );
                        ui.painter().line_segment(
                            [pos2(rect.left(), rect.top() - 8.0), pos2(rect.right(), rect.top() - 8.0)],
                            Stroke::new(1.0_f32, HAIRLINE),
                        );
                        if resp.clicked() {
                            self.active_tab = Tab::Account;
                        }
                    }
                });
            });
    }

    fn draw_wave_hero(&mut self, ctx: &egui::Context) {
        let snap = self.audio.snapshot();
        let cur_track = self.current_track.clone();
        let cur_cover = cur_track.as_ref().and_then(|t| t.cover_url("400x400"));
        if let Some(ref url) = cur_cover {
            self.ensure_cover(url);
        }
        let is_liked = cur_track
            .as_ref()
            .map(|t| self.liked_ids.contains(&t.id))
            .unwrap_or(false);

        let mut do_prev = false;
        let mut do_toggle = false;
        let mut do_next = false;
        let mut do_like: Option<String> = None;
        let mut do_refresh = false;
        let mut do_open_queue = false;
        let mut do_open_lyrics = false;
        let mut do_toggle_mute = false;
        let mut do_add_to_playlist: Option<(u64, TrackItem)> = None;
        let mut do_select_station: Option<(String, String)> = None;
        let mut new_volume: Option<f32> = None;
        let mut seek_target: Option<Duration> = None;
        let active_station_id = self.wave_station_id.clone();
        let active_station_name = self.wave_station_name.clone();

        // Rebuild context-ranked 100+ station list only when track, active station, or dashboard changes
        let track_key = format!(
            "{}|{}|{}",
            cur_track.as_ref().map(|t| t.id.as_str()).unwrap_or(""),
            active_station_id,
            self.wave_stations.len()
        );
        if self.wave_pills_track_key != track_key {
            let (tt, ta, tal) = match cur_track.as_ref() {
                Some(t) => (t.title.as_str(), t.artists.as_str(), t.album.as_str()),
                None => ("", "", ""),
            };
            self.wave_pills_cache = stations::build_ranked_station_list(
                &active_station_id,
                &self.wave_stations,
                tt,
                ta,
                tal,
            );
            self.wave_pills_track_key = track_key;
            self.wave_pills_target_x = 0.0;
        }
        let chips_list = self.wave_pills_cache.clone();
        let mut pills_scroll_x = self.wave_pills_scroll_x;
        let mut pills_target_x = self.wave_pills_target_x;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_ROOT))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let pulse = if snap.is_playing && !snap.is_paused {
                    0.95 + (self.started_instant.elapsed().as_secs_f32() * 0.9).sin() * 0.05
                } else {
                    0.82
                };
                self.draw_ambient_glow(ctx, ui, rect, pulse);

                // Pure centered My Wave hero stage with subtle quick-station pills at the bottom
                let stage_rect = rect;
                let stage_cx = stage_rect.center().x;
                let stage_cy = stage_rect.center().y;
                let h = stage_rect.height();
                let show_pills = !chips_list.is_empty();
                let pills_reserve = if show_pills { 56.0_f32 } else { 0.0_f32 };

                let cover_dim = ((h - pills_reserve) * 0.24).clamp(100.0, 188.0);
                let title_size = ((h - pills_reserve) * 0.066).clamp(26.0, 50.0);
                let pill_w = (stage_rect.width() * 0.54).clamp(250.0, 440.0);
                let pill_h = 46.0_f32;
                let play_d = ((h - pills_reserve) * 0.085).clamp(50.0, 62.0);

                if let Some(ref t) = cur_track {
                    // Total height of stacked elements: headline + gap + cover + gap + pill + gap + transport + gap + volume bar
                    let block_h = title_size + 20.0 + cover_dim + 20.0 + pill_h + 16.0 + play_d + 20.0 + 20.0;
                    let mut y = (stage_cy - pills_reserve * 0.45 - block_h * 0.5).max(stage_rect.top() + 36.0);

                    // Top subtle label
                    let top_label = if active_station_id == "user:onyourwave" {
                        "Моя волна".to_string()
                    } else {
                        format!("Моя волна · {active_station_name}")
                    };
                    ui.painter().text(
                        pos2(stage_cx, (stage_rect.top() + 26.0).min(y - 16.0)),
                        Align2::CENTER_CENTER,
                        top_label,
                        FontId::proportional(14.0),
                        ACCENT,
                    );

                    // Big artist headline
                    let artist_label = truncate_chars(&t.artists, 26);
                    ui.painter().text(
                        pos2(stage_cx, y + title_size * 0.5),
                        Align2::CENTER_CENTER,
                        artist_label,
                        FontId::proportional(title_size),
                        Color32::WHITE,
                    );
                    y += title_size + 22.0;

                    // Album cover
                    let cover_rect = Rect::from_center_size(
                        pos2(stage_cx, y + cover_dim * 0.5),
                        Vec2::splat(cover_dim),
                    );
                    if let Some(tex) = cur_cover.as_ref().and_then(|u| self.covers.get(u)) {
                        ui.painter().image(
                            tex.id(),
                            cover_rect,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        ui.painter().rect_filled(
                            cover_rect,
                            CornerRadius::same(16),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                        );
                    }
                    y += cover_dim + 22.0;

                    // Original-style control row: [mute] [  pill seek bar w/ title  ] [heart] [lyrics] [queue]
                    let row_cy = y + pill_h * 0.5;
                    let pill_rect = Rect::from_center_size(pos2(stage_cx, row_cy), Vec2::new(pill_w, pill_h));

                    // Mute icon (left of pill)
                    let mute_rect = Rect::from_center_size(pos2(pill_rect.left() - 32.0, row_cy), Vec2::splat(38.0));
                    let mute_resp = ui.interact(mute_rect, ui.id().with("wave_mute"), Sense::click());
                    if mute_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().circle_filled(
                        mute_rect.center(),
                        19.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, if mute_resp.hovered() { 32 } else { 16 }),
                    );
                    let vol_icon = if self.cfg.volume <= 0.001 {
                        Icon::VolumeMute
                    } else if self.cfg.volume < 0.5 {
                        Icon::VolumeLow
                    } else {
                        Icon::VolumeHigh
                    };
                    icons::paint(ui.painter(), mute_rect.shrink(11.0), vol_icon, Color32::WHITE);
                    if mute_resp.clicked() {
                        do_toggle_mute = true;
                    }

                    // Pill seek bar (dark translucent bg + subtle accent progress fill -> white text ALWAYS readable!)
                    let elapsed = self.elapsed_duration();
                    let total = Duration::from_millis(t.duration_ms);
                    let frac = if total.as_secs_f32() > 0.0 {
                        (elapsed.as_secs_f32() / total.as_secs_f32()).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let pill_resp = ui.interact(pill_rect, ui.id().with("wave_pill"), Sense::click_and_drag());
                    if pill_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().rect_filled(
                        pill_rect,
                        CornerRadius::same(23),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                    );
                    if frac > 0.0 {
                        let fill_w = (pill_rect.width() * frac).clamp(0.0, pill_rect.width());
                        let clip = Rect::from_min_size(
                            pill_rect.min,
                            Vec2::new(fill_w, pill_rect.height()),
                        );
                        ui.painter().with_clip_rect(clip).rect_filled(
                            pill_rect,
                            CornerRadius::same(23),
                            Color32::from_rgba_unmultiplied(255, 204, 0, 72),
                        );
                    }
                    ui.painter().rect_stroke(
                        pill_rect,
                        CornerRadius::same(23),
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 36)),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        pill_rect.center(),
                        Align2::CENTER_CENTER,
                        truncate_chars(&t.title, 34),
                        FontId::proportional(14.5),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        pos2(pill_rect.left() + 16.0, row_cy),
                        Align2::LEFT_CENTER,
                        format_duration(elapsed),
                        FontId::proportional(11.0),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 170),
                    );
                    ui.painter().text(
                        pos2(pill_rect.right() - 16.0, row_cy),
                        Align2::RIGHT_CENTER,
                        format_duration(total),
                        FontId::proportional(11.0),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 170),
                    );
                    if total.as_secs_f32() > 0.0 && (pill_resp.clicked() || pill_resp.drag_stopped()) {
                        if let Some(p) = pill_resp.interact_pointer_pos() {
                            let ratio = ((p.x - pill_rect.left()) / pill_rect.width()).clamp(0.0, 1.0);
                            seek_target = Some(Duration::from_secs_f32(total.as_secs_f32() * ratio));
                        }
                    }

                    // Right of pill: [heart] [lyrics] [queue]
                    let heart_r = Rect::from_center_size(pos2(pill_rect.right() + 30.0, row_cy), Vec2::splat(36.0));
                    let heart_resp = ui.interact(heart_r, ui.id().with("wave_heart"), Sense::click());
                    if heart_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().circle_filled(
                        heart_r.center(),
                        18.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, if heart_resp.hovered() { 32 } else { 16 }),
                    );
                    icons::paint(
                        ui.painter(),
                        heart_r.shrink(10.0),
                        if is_liked { Icon::HeartFilled } else { Icon::Heart },
                        if is_liked { ACCENT } else { Color32::WHITE },
                    );
                    if heart_resp.clicked() {
                        do_like = Some(t.id.clone());
                    }

                    let lyr_r = Rect::from_center_size(pos2(heart_r.right() + 26.0, row_cy), Vec2::splat(36.0));
                    let lyr_resp = ui.interact(lyr_r, ui.id().with("wave_lyr"), Sense::click());
                    if lyr_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().circle_filled(
                        lyr_r.center(),
                        18.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, if lyr_resp.hovered() { 32 } else { 16 }),
                    );
                    icons::paint(ui.painter(), lyr_r.shrink(10.0), Icon::Lyrics, Color32::WHITE);
                    if lyr_resp.clicked() {
                        do_open_lyrics = true;
                    }

                    let q_r = Rect::from_center_size(pos2(lyr_r.right() + 26.0, row_cy), Vec2::splat(36.0));
                    let q_resp = ui.interact(q_r, ui.id().with("wave_q"), Sense::click());
                    if q_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().circle_filled(
                        q_r.center(),
                        18.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, if q_resp.hovered() { 32 } else { 16 }),
                    );
                    icons::paint(ui.painter(), q_r.shrink(10.0), Icon::Queue, Color32::WHITE);
                    if q_resp.clicked() {
                        do_open_queue = true;
                    }

                    // ⋮ menu button on My Wave (left-click only, no right-click menu)
                    let m_r = Rect::from_center_size(pos2(q_r.right() + 26.0, row_cy), Vec2::splat(36.0));
                    let m_resp = ui.interact(m_r, ui.id().with("wave_more"), Sense::click());
                    if m_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().circle_filled(
                        m_r.center(),
                        18.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, if m_resp.hovered() { 32 } else { 16 }),
                    );
                    icons::paint(ui.painter(), m_r.shrink(10.0), Icon::More, Color32::WHITE);
                    let wave_popup_id = ui.make_persistent_id("wave_track_menu_popup");
                    if m_resp.clicked() {
                        ui.memory_mut(|mem| mem.toggle_popup(wave_popup_id));
                    }
                    let playlists_snap = self.playlists.clone();
                    let wave_track_snap = t.clone();
                    let wave_liked = is_liked;
                    egui::popup::popup_below_widget(
                        ui,
                        wave_popup_id,
                        &m_resp,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui| {
                            ui.set_min_width(184.0);
                            if menu_row_btn(ui, if wave_liked { "Убрать из коллекции" } else { "В коллекцию" }) {
                                do_like = Some(wave_track_snap.id.clone());
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            if !playlists_snap.is_empty() && wave_track_snap.local_path.is_none() {
                                ui.add_space(2.0);
                                ui.painter().line_segment(
                                    [
                                        pos2(ui.available_rect_before_wrap().left() + 6.0, ui.cursor().top()),
                                        pos2(ui.available_rect_before_wrap().right() - 6.0, ui.cursor().top()),
                                    ],
                                    Stroke::new(1.0_f32, HAIRLINE),
                                );
                                ui.add_space(4.0);
                                ui.label(RichText::new("  В плейлист").size(11.0).color(TEXT_MUTED));
                                for pl in &playlists_snap {
                                    if menu_row_btn(ui, &pl.title) {
                                        do_add_to_playlist = Some((pl.kind, wave_track_snap.clone()));
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                }
                            }
                        },
                    );

                    y += pill_h + 18.0;

                    // Centered main transport row: [Prev]  (yellow Play/Pause)  [Next]
                    let t_cy = y + play_d * 0.5;
                    let prev_r = Rect::from_center_size(pos2(stage_cx - play_d * 1.1, t_cy), Vec2::splat(42.0));
                    let play_r = Rect::from_center_size(pos2(stage_cx, t_cy), Vec2::splat(play_d));
                    let next_r = Rect::from_center_size(pos2(stage_cx + play_d * 1.1, t_cy), Vec2::splat(42.0));

                    let prev_resp = ui.interact(prev_r, ui.id().with("wave_prev"), Sense::click());
                    let play_resp = ui.interact(play_r, ui.id().with("wave_play"), Sense::click());
                    let next_resp = ui.interact(next_r, ui.id().with("wave_next"), Sense::click());
                    if prev_resp.hovered() || play_resp.hovered() || next_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if prev_resp.hovered() {
                        ui.painter().circle_filled(prev_r.center(), 21.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24));
                    }
                    if next_resp.hovered() {
                        ui.painter().circle_filled(next_r.center(), 21.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24));
                    }
                    icons::paint(ui.painter(), prev_r.shrink(11.0), Icon::Prev, Color32::WHITE);

                    ui.painter().circle_filled(
                        play_r.center(),
                        play_d * 0.5,
                        if play_resp.hovered() {
                            Color32::from_rgb(0xFF, 0xD8, 0x33)
                        } else {
                            ACCENT
                        },
                    );
                    icons::paint(
                        ui.painter(),
                        play_r.shrink(play_d * 0.28),
                        if snap.is_playing && !snap.is_paused {
                            Icon::Pause
                        } else {
                            Icon::Play
                        },
                        Color32::BLACK,
                    );
                    icons::paint(ui.painter(), next_r.shrink(11.0), Icon::Next, Color32::WHITE);

                    if prev_resp.clicked() {
                        do_prev = true;
                    }
                    if play_resp.clicked() {
                        do_toggle = true;
                    }
                    if next_resp.clicked() {
                        do_next = true;
                    }

                    // Sleek centered volume slider right below transport controls
                    let vol_y = t_cy + play_d * 0.5 + 24.0;
                    let vol_w = 148.0_f32;
                    let vol = self.cfg.volume.clamp(0.0, 1.0);
                    let vol_tr = Rect::from_center_size(pos2(stage_cx, vol_y), Vec2::new(vol_w, 4.0));
                    let vol_hit = vol_tr.expand2(Vec2::new(6.0, 12.0));
                    let vol_resp = ui.interact(vol_hit, ui.id().with("wave_vol"), Sense::click_and_drag());
                    if vol_resp.hovered() || vol_resp.dragged() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let vi = if vol <= 0.001 {
                        Icon::VolumeMute
                    } else if vol < 0.5 {
                        Icon::VolumeLow
                    } else {
                        Icon::VolumeHigh
                    };
                    let vi_rect = Rect::from_center_size(pos2(vol_tr.left() - 20.0, vol_y), Vec2::splat(16.0));
                    let vi_resp = ui.interact(vi_rect.expand(4.0), ui.id().with("wave_vol_ico"), Sense::click());
                    if vi_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    icons::paint(ui.painter(), vi_rect, vi, TEXT_SECONDARY);
                    if vi_resp.clicked() {
                        do_toggle_mute = true;
                    }

                    ui.painter().rect_filled(vol_tr, CornerRadius::same(2), Color32::from_rgba_unmultiplied(255, 255, 255, 28));
                    if vol > 0.001 {
                        let fill = Rect::from_min_size(vol_tr.min, Vec2::new(vol_w * vol, 4.0));
                        ui.painter().rect_filled(fill, CornerRadius::same(2), Color32::WHITE);
                    }
                    ui.painter().circle_filled(
                        pos2(vol_tr.left() + vol_w * vol, vol_y),
                        if vol_resp.hovered() || vol_resp.dragged() { 6.0 } else { 4.5 },
                        Color32::WHITE,
                    );
                    if vol_resp.clicked() || vol_resp.dragged() {
                        if let Some(p) = vol_resp.interact_pointer_pos() {
                            new_volume = Some(((p.x - vol_tr.left()) / vol_w).clamp(0.0, 1.0));
                        }
                    }
                    ui.painter().text(
                        pos2(vol_tr.right() + 12.0, vol_y),
                        Align2::LEFT_CENTER,
                        format!("{}%", (vol * 100.0).round() as u32),
                        FontId::proportional(11.5),
                        TEXT_SECONDARY,
                    );
                } else {
                    ui.painter().text(
                        pos2(stage_cx, stage_cy - 20.0),
                        Align2::CENTER_CENTER,
                        if self.wave_loading {
                            "Подбираем вашу волну..."
                        } else {
                            "Моя волна"
                        },
                        FontId::proportional(34.0),
                        Color32::WHITE,
                    );
                    if !self.wave_loading {
                        let start_r = Rect::from_center_size(pos2(stage_cx, stage_cy + 36.0), Vec2::new(164.0, 44.0));
                        let s_resp = ui.interact(start_r, ui.id().with("wave_start"), Sense::click());
                        if s_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        ui.painter().rect_filled(start_r, CornerRadius::same(22), ACCENT);
                        ui.painter().text(
                            start_r.center(),
                            Align2::CENTER_CENTER,
                            "Запустить",
                            FontId::proportional(15.0),
                            Color32::BLACK,
                        );
                        if s_resp.clicked() {
                            do_refresh = true;
                        }
                    }
                }

                // Smooth wheel-scrollable carousel of 100+ track-contextual Rotor station pills
                if show_pills {
                    let chip_h = 32.0_f32;
                    let gap = 8.0_f32;
                    let font = FontId::proportional(12.0);
                    let widths: Vec<f32> = chips_list
                        .iter()
                        .map(|(_, label, _)| {
                            let short = truncate_chars(label, 22);
                            let galley = ui.painter().layout_no_wrap(short, font.clone(), Color32::WHITE);
                            (galley.size().x + 34.0).clamp(84.0, 190.0)
                        })
                        .collect();
                    let total_w: f32 = widths.iter().sum::<f32>()
                        + gap * (chips_list.len().saturating_sub(1) as f32);

                    // Show 3 to 5 pills at a time depending on window width
                    let visible_target = if stage_rect.width() >= 960.0 {
                        5
                    } else if stage_rect.width() >= 700.0 {
                        4
                    } else {
                        3
                    };
                    let est_avg = 136.0_f32;
                    let view_w = (visible_target as f32 * est_avg + (visible_target - 1) as f32 * gap)
                        .min((stage_rect.width() - 96.0).max(260.0));
                    let chips_y = (stage_rect.bottom() - 30.0).max(stage_cy + 142.0);
                    let strip_rect = Rect::from_center_size(
                        pos2(stage_cx, chips_y),
                        Vec2::new(view_w, chip_h + 6.0),
                    );
                    let max_scroll = (total_w - view_w).max(0.0);

                    // Mouse wheel scrolling while hovering the strip
                    let hovered_strip = ui.input(|i| {
                        i.pointer
                            .hover_pos()
                            .map(|p| strip_rect.expand2(Vec2::new(28.0, 14.0)).contains(p))
                            .unwrap_or(false)
                    });
                    if hovered_strip && max_scroll > 0.0 {
                        let (sd_x, sd_y) = ui.input(|i| (i.smooth_scroll_delta.x, i.smooth_scroll_delta.y));
                        let delta = if sd_x.abs() > sd_y.abs() { sd_x } else { sd_y };
                        if delta.abs() > 0.01 {
                            pills_target_x = (pills_target_x - delta * 2.1).clamp(0.0, max_scroll);
                        }
                    }

                    // Left / right subtle arrow buttons
                    let arrow_size = Vec2::splat(26.0);
                    let left_r = Rect::from_center_size(pos2(strip_rect.left() - 20.0, chips_y), arrow_size);
                    let right_r = Rect::from_center_size(pos2(strip_rect.right() + 20.0, chips_y), arrow_size);
                    let left_resp = ui.interact(left_r, ui.id().with("wave_pills_left"), Sense::click());
                    let right_resp = ui.interact(right_r, ui.id().with("wave_pills_right"), Sense::click());
                    if left_resp.hovered() && pills_target_x > 1.0 {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if right_resp.hovered() && pills_target_x < max_scroll - 1.0 {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if pills_target_x > 1.0 {
                        ui.painter().circle_filled(
                            left_r.center(),
                            13.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, if left_resp.hovered() { 34 } else { 14 }),
                        );
                        ui.painter().text(left_r.center(), Align2::CENTER_CENTER, "‹", FontId::proportional(17.0), Color32::WHITE);
                        if left_resp.clicked() {
                            pills_target_x = (pills_target_x - 240.0).max(0.0);
                        }
                    }
                    if pills_target_x < max_scroll - 1.0 {
                        ui.painter().circle_filled(
                            right_r.center(),
                            13.0,
                            Color32::from_rgba_unmultiplied(255, 255, 255, if right_resp.hovered() { 34 } else { 14 }),
                        );
                        ui.painter().text(right_r.center(), Align2::CENTER_CENTER, "›", FontId::proportional(17.0), Color32::WHITE);
                        if right_resp.clicked() {
                            pills_target_x = (pills_target_x + 240.0).min(max_scroll);
                        }
                    }

                    // Smooth exponential interpolation toward target offset
                    pills_target_x = pills_target_x.clamp(0.0, max_scroll);
                    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
                    let diff = pills_target_x - pills_scroll_x;
                    if diff.abs() > 0.25 {
                        pills_scroll_x += diff * (1.0 - (-dt * 12.0).exp());
                        ctx.request_repaint();
                    } else {
                        pills_scroll_x = pills_target_x;
                    }

                    // Draw clipped pills inside strip_rect
                    let clip_painter = ui.painter().with_clip_rect(strip_rect);
                    let mut cur_x = strip_rect.left() - pills_scroll_x;
                    for (i, ((sid, label, dot_col), cw)) in chips_list.iter().zip(widths.iter()).enumerate() {
                        let next_x = cur_x + cw;
                        if next_x >= strip_rect.left() - 2.0 && cur_x <= strip_rect.right() + 2.0 {
                            let chip_r = Rect::from_min_size(
                                pos2(cur_x, chips_y - chip_h * 0.5),
                                Vec2::new(*cw, chip_h),
                            );
                            let vis_hit = chip_r.intersect(strip_rect);
                            let c_resp = ui.interact(
                                vis_hit,
                                ui.id().with(("wave_chip", i, sid)),
                                Sense::click(),
                            );
                            if c_resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let is_active = *sid == active_station_id;
                            let bg = if is_active {
                                Color32::from_rgba_unmultiplied(dot_col.r(), dot_col.g(), dot_col.b(), 52)
                            } else if c_resp.hovered() {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 30)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 14)
                            };
                            let border = if is_active {
                                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(dot_col.r(), dot_col.g(), dot_col.b(), 150))
                            } else {
                                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 26))
                            };
                            clip_painter.rect_filled(chip_r, CornerRadius::same(16), bg);
                            clip_painter.rect_stroke(chip_r, CornerRadius::same(16), border, egui::StrokeKind::Inside);
                            clip_painter.circle_filled(
                                pos2(chip_r.left() + 12.0, chip_r.center().y),
                                4.0,
                                *dot_col,
                            );
                            clip_painter.text(
                                pos2(chip_r.left() + 22.0, chip_r.center().y),
                                Align2::LEFT_CENTER,
                                truncate_chars(label, 22),
                                font.clone(),
                                if is_active || c_resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 215)
                                },
                            );
                            if c_resp.clicked() && !is_active {
                                do_select_station = Some((sid.clone(), label.clone()));
                            }
                        }
                        cur_x = next_x + gap;
                    }
                }
            });

        self.wave_pills_scroll_x = pills_scroll_x;
        self.wave_pills_target_x = pills_target_x;

        if do_toggle_mute {
            if self.cfg.volume > 0.001 {
                self.last_nonzero_volume = self.cfg.volume;
                new_volume = Some(0.0);
            } else {
                new_volume = Some(self.last_nonzero_volume.max(0.25));
            }
        }
        if let Some(v) = new_volume {
            self.cfg.volume = v;
            if v > 0.01 {
                self.last_nonzero_volume = v;
            }
            self.audio.set_volume(v);
            self.cfg.save();
        }
        if do_prev {
            self.play_prev();
        }
        if do_toggle {
            self.toggle_play_pause();
        }
        if do_next {
            self.play_next(true);
        }
        if let Some(id) = do_like {
            self.toggle_like(id);
        }
        if let Some((kind, track)) = do_add_to_playlist {
            self.add_track_to_playlist(kind, &track);
        }
        if do_refresh {
            self.load_wave(false, true);
        }
        if let Some((sid, sname)) = do_select_station {
            self.wave_station_id = sid;
            self.wave_station_name = sname;
            self.wave_loading = false;
            self.load_wave(false, true);
        }
        if do_open_queue {
            self.active_tab = Tab::Queue;
        }
        if do_open_lyrics {
            self.active_tab = Tab::Lyrics;
            if let Some(t) = self.current_track.clone() {
                self.ensure_lyrics(&t);
            }
        }
        if let Some(pos) = seek_target {
            self.seek_to(pos);
        }
    }

    fn draw_lyrics_split(&mut self, ctx: &egui::Context) {
        let cur_track = self.current_track.clone();
        let cur_cover = cur_track.as_ref().and_then(|t| t.cover_url("400x400"));
        if let Some(ref url) = cur_cover {
            self.ensure_cover(url);
        }
        if let Some(ref t) = cur_track {
            self.ensure_lyrics(t);
        }

        let elapsed = self.elapsed_duration();
        let mut seek_target: Option<Duration> = None;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_ROOT))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                self.draw_ambient_glow(ctx, ui, rect, 0.72);

                ui.add_space(20.0);
                ui.columns(2, |cols| {
                    // Left: Large cover + title + artist + minimal seek bar
                    cols[0].vertical_centered(|ui| {
                        ui.add_space((rect.height() * 0.14).max(24.0));
                        let cover_size = Vec2::splat(300.0);
                        if let Some(tex) = cur_cover.as_ref().and_then(|u| self.covers.get(u)) {
                            ui.add(
                                egui::Image::new(tex)
                                    .fit_to_exact_size(cover_size)
                                    .corner_radius(CornerRadius::same(18)),
                            );
                        } else {
                            let (c_rect, _) = ui.allocate_exact_size(cover_size, Sense::hover());
                            ui.painter().rect_filled(c_rect, CornerRadius::same(18), BG_CARD);
                            ui.painter().text(
                                c_rect.center(),
                                Align2::CENTER_CENTER,
                                "♪",
                                FontId::proportional(64.0),
                                TEXT_MUTED,
                            );
                        }
                        ui.add_space(18.0);
                        if let Some(ref t) = cur_track {
                            ui.label(RichText::new(&t.title).size(20.0).strong().color(Color32::WHITE));
                            ui.add_space(4.0);
                            ui.label(RichText::new(&t.artists).size(14.0).color(TEXT_MUTED));
                            ui.add_space(14.0);

                            let total = Duration::from_millis(t.duration_ms);
                            let frac = if total.as_secs_f32() > 0.0 {
                                (elapsed.as_secs_f32() / total.as_secs_f32()).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            let (bar_rect, resp) =
                                ui.allocate_exact_size(Vec2::new(280.0, 12.0), Sense::click_and_drag());
                            let tr = Rect::from_center_size(bar_rect.center(), Vec2::new(280.0, 4.0));
                            ui.painter().rect_filled(
                                tr,
                                CornerRadius::same(2),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 45),
                            );
                            let fill = Rect::from_min_size(tr.min, Vec2::new(280.0 * frac, 4.0));
                            ui.painter().rect_filled(fill, CornerRadius::same(2), Color32::WHITE);
                            if total.as_secs_f32() > 0.0 && (resp.clicked() || resp.drag_stopped()) {
                                if let Some(p) = resp.interact_pointer_pos() {
                                    let ratio = ((p.x - tr.left()) / 280.0).clamp(0.0, 1.0);
                                    seek_target = Some(Duration::from_secs_f32(total.as_secs_f32() * ratio));
                                }
                            }
                        }
                    });

                    // Right: Live synced clickable lyrics (like Yandex Music!)
                    cols[1].vertical_centered(|ui| {
                        let Some(ref t) = cur_track else {
                            ui.add_space(120.0);
                            ui.label(RichText::new("Выберите трек").size(20.0).color(TEXT_MUTED));
                            return;
                        };
                        let is_loading = self.lyrics_loading.contains(&t.id);
                        let cached = self.lyrics_cache.get(&t.id).cloned().flatten();

                        if is_loading && cached.is_none() {
                            ui.add_space(140.0);
                            ui.label(RichText::new("Поиск текста (LRCLIB / Яндекс)...").size(16.0).color(TEXT_MUTED));
                            return;
                        }

                        let Some(data) = cached else {
                            ui.add_space(140.0);
                            ui.label(RichText::new("Текст для этого трека не найден").size(18.0).color(TEXT_MUTED));
                            ui.add_space(6.0);
                            ui.label(RichText::new("Проверены LRCLIB и Яндекс Музыка").size(12.5).color(TEXT_MUTED));
                            return;
                        };

                        ui.label(
                            RichText::new(&data.source)
                                .size(11.5)
                                .color(Color32::from_rgba_unmultiplied(255, 255, 255, 130)),
                        );
                        ui.add_space(10.0);

                        let active_idx = if data.synced {
                            lyrics::active_line_index(&data.lines, elapsed)
                        } else {
                            None
                        };
                        let should_scroll = active_idx != self.last_lyric_idx && active_idx.is_some();
                        if should_scroll {
                            self.last_lyric_idx = active_idx;
                        }

                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.add_space(rect.height() * 0.18);
                                let max_w = (ui.available_width() - 36.0).max(240.0);
                                for (i, line) in data.lines.iter().enumerate() {
                                    let is_active = active_idx == Some(i);
                                    let dist = active_idx
                                        .map(|a| a.abs_diff(i))
                                        .unwrap_or(1);

                                    let (font_size, alpha) = if !data.synced {
                                        (19.0, 220u8)
                                    } else if is_active {
                                        (26.0, 255)
                                    } else {
                                        match dist {
                                            1 => (20.0, 145),
                                            2 => (18.0, 95),
                                            3 => (16.5, 62),
                                            _ => (15.5, 38),
                                        }
                                    };

                                    let sense = if data.synced { Sense::click() } else { Sense::hover() };
                                    let text_col = if is_active {
                                        Color32::WHITE
                                    } else {
                                        Color32::from_rgba_unmultiplied(255, 255, 255, alpha)
                                    };

                                    let mut rt = RichText::new(&line.text)
                                        .size(font_size)
                                        .color(text_col);
                                    if is_active {
                                        rt = rt.strong();
                                    }

                                    let resp = ui.add_sized(
                                        [max_w, 0.0],
                                        egui::Label::new(rt).wrap().sense(sense),
                                    );

                                    if data.synced && resp.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        let r = resp.rect.expand2(Vec2::new(10.0, 3.0));
                                        ui.painter().rect_filled(
                                            r,
                                            CornerRadius::same(8),
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                                        );
                                    }

                                    if data.synced && resp.clicked() {
                                        seek_target = Some(line.time);
                                        self.last_lyric_idx = Some(i);
                                    }

                                    if should_scroll && is_active {
                                        resp.scroll_to_me(Some(Align::Center));
                                    }

                                    ui.add_space(if is_active { 12.0 } else { 10.0 });
                                }
                                ui.add_space(rect.height() * 0.35);
                            });
                    });
                });
            });

        if let Some(pos) = seek_target {
            self.seek_to(pos);
        }
    }

    fn draw_queue_split(&mut self, ctx: &egui::Context) {
        let cur_track = self.current_track.clone();
        let cur_cover = cur_track.as_ref().and_then(|t| t.cover_url("400x400"));
        if let Some(ref url) = cur_cover {
            self.ensure_cover(url);
        }

        let mut play_idx: Option<usize> = None;
        let mut like_id: Option<String> = None;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_ROOT))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                self.draw_ambient_glow(ctx, ui, rect, 0.72);

                ui.add_space(24.0);
                ui.columns(2, |cols| {
                    // Left: Large cover & current track
                    cols[0].vertical_centered(|ui| {
                        ui.add_space((rect.height() * 0.14).max(24.0));
                        let cover_size = Vec2::splat(300.0);
                        if let Some(tex) = cur_cover.as_ref().and_then(|u| self.covers.get(u)) {
                            ui.add(
                                egui::Image::new(tex)
                                    .fit_to_exact_size(cover_size)
                                    .corner_radius(CornerRadius::same(18)),
                            );
                        } else {
                            let (c_rect, _) = ui.allocate_exact_size(cover_size, Sense::hover());
                            ui.painter().rect_filled(c_rect, CornerRadius::same(18), BG_CARD);
                            ui.painter().text(
                                c_rect.center(),
                                Align2::CENTER_CENTER,
                                "♪",
                                FontId::proportional(64.0),
                                TEXT_MUTED,
                            );
                        }
                        ui.add_space(18.0);
                        if let Some(ref t) = cur_track {
                            ui.label(RichText::new(&t.title).size(20.0).strong().color(Color32::WHITE));
                            ui.add_space(4.0);
                            ui.label(RichText::new(&t.artists).size(14.0).color(TEXT_MUTED));
                        } else {
                            ui.label(RichText::new("Очередь пуста").size(18.0).color(TEXT_MUTED));
                        }
                    });

                    // Right: Now playing + Queue list
                    cols[1].add_space(12.0);
                    let queue = self.queue.clone();
                    let cur_idx = self.current_index;
                    egui::ScrollArea::vertical().show(&mut cols[1], |ui| {
                        ui.label(RichText::new("Сейчас играет").size(12.5).color(TEXT_MUTED));
                        ui.label(
                            RichText::new(if self.wave_active { "Моя волна" } else { "Очередь" })
                                .size(22.0)
                                .strong()
                                .color(Color32::WHITE),
                        );
                        ui.add_space(12.0);

                        for (idx, t) in queue.iter().enumerate() {
                            let cover_url = t.cover_url("100x100");
                            let is_cur = cur_idx == Some(idx);
                            let is_liked = self.liked_ids.contains(&t.id);
                            let tex = cover_url.as_ref().and_then(|u| self.covers.get(u));
                            let (clicked, liked_clicked, _, q_row_resp) =
                                draw_track_row_ctx(ui, t, tex, is_cur, is_liked, ui.available_width() - 18.0);
                            if ui.is_rect_visible(q_row_resp.rect) {
                                if let Some(ref url) = cover_url {
                                    self.ensure_cover(url);
                                }
                            }
                            if clicked {
                                play_idx = Some(idx);
                            }
                            if liked_clicked {
                                like_id = Some(t.id.clone());
                            }
                        }
                    });
                });
            });

        if let Some(idx) = play_idx {
            self.play_queue_index(idx);
        }
        if let Some(id) = like_id {
            self.toggle_like(id);
        }
    }

    fn bg_root(&self) -> Color32 {
        match self.cfg.theme {
            AppTheme::Graphite => BG_ROOT,
            AppTheme::Oled => Color32::BLACK,
        }
    }

    fn bg_sidebar(&self) -> Color32 {
        match self.cfg.theme {
            AppTheme::Graphite => BG_SIDEBAR,
            AppTheme::Oled => Color32::BLACK,
        }
    }

    fn bg_bar(&self) -> Color32 {
        match self.cfg.theme {
            AppTheme::Graphite => BG_BAR,
            AppTheme::Oled => Color32::from_rgb(0x05, 0x05, 0x06),
        }
    }

    fn bg_card(&self) -> Color32 {
        match self.cfg.theme {
            AppTheme::Graphite => BG_CARD,
            AppTheme::Oled => Color32::from_rgb(0x0E, 0x0E, 0x11),
        }
    }

    fn apply_selected_theme(&self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = self.bg_root();
        visuals.panel_fill = self.bg_sidebar();
        visuals.widgets.inactive.bg_fill = self.bg_card();
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x3A, 0x3A, 0x46));
        visuals.widgets.hovered.bg_fill = BG_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x55, 0x55, 0x66));
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::BLACK);
        ctx.set_visuals(visuals);
    }

    fn draw_settings_extra(&mut self, ui: &mut egui::Ui, card_w: f32) {
        ui.add_space(14.0);
        let card_bg = self.bg_card();
        Frame::new()
            .fill(card_bg)
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_width(card_w);
                ui.label(RichText::new("Аудио, внешний вид и интеграции").size(16.0).strong().color(TEXT_PRIMARY));
                ui.add_space(10.0);

                // Output device selector
                ui.horizontal(|ui| {
                    ui.label("Устройство вывода:");
                    let selected_label = self
                        .cfg
                        .audio_device
                        .clone()
                        .unwrap_or_else(|| "По умолчанию".to_string());
                    egui::ComboBox::from_id_salt("audio_dev_combo")
                        .selected_text(truncate_chars(&selected_label, 34))
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_value(&mut self.cfg.audio_device, None, "По умолчанию")
                                .clicked()
                            {
                                self.audio.set_device(None);
                                self.cfg.save();
                            }
                            for dev in self.output_devices.clone() {
                                if ui
                                    .selectable_value(
                                        &mut self.cfg.audio_device,
                                        Some(dev.clone()),
                                        truncate_chars(&dev, 40),
                                    )
                                    .clicked()
                                {
                                    self.audio.set_device(Some(dev));
                                    self.cfg.save();
                                }
                            }
                        });
                });
                ui.add_space(8.0);

                if ui
                    .checkbox(&mut self.cfg.normalize_audio, "Нормализация громкости (мягкий лимитер)")
                    .changed()
                {
                    self.audio.set_normalize(self.cfg.normalize_audio);
                    self.cfg.save();
                }

                if ui
                    .checkbox(&mut self.cfg.discord_rpc, "Discord Rich Presence")
                    .changed()
                {
                    self.cfg.save();
                    self.sync_discord();
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Тема:");
                    if ui
                        .selectable_label(self.cfg.theme == AppTheme::Graphite, "Графит")
                        .clicked()
                    {
                        self.cfg.theme = AppTheme::Graphite;
                        self.cfg.save();
                        self.apply_selected_theme(ui.ctx());
                    }
                    if ui
                        .selectable_label(self.cfg.theme == AppTheme::Oled, "OLED чёрная")
                        .clicked()
                    {
                        self.cfg.theme = AppTheme::Oled;
                        self.cfg.save();
                        self.apply_selected_theme(ui.ctx());
                    }
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("Открыть локальные файлы…").clicked() {
                        self.open_local_files();
                    }
                    if ui.button("Проверить обновления").clicked() {
                        self.check_updates();
                    }
                    ui.label(
                        RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .size(12.0)
                            .color(TEXT_MUTED),
                    );
                });

                if let Some((ref msg, ref url_opt)) = self.update_status.clone() {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(msg).size(12.0).color(TEXT_SECONDARY));
                        if self.update_asset_url.is_some() && !self.update_downloading {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Скачать и установить")
                                            .size(12.0)
                                            .color(Color32::BLACK),
                                    )
                                    .fill(ACCENT)
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                self.install_update();
                            }
                        }
                        if let Some(u) = url_opt {
                            if ui.link("GitHub").clicked() {
                                let _ = open::that_detached(u);
                            }
                        }
                    });
                }
            });
    }

    fn draw_list_view(&mut self, ctx: &egui::Context) {
        let mut play_idx: Option<usize> = None;
        let mut like_id: Option<String> = None;
        let mut do_clear_cache = false;
        let mut do_logout = false;
        let mut do_search = false;
        let mut do_delete_playlist: Option<u64> = None;
        let mut do_add_to_playlist: Option<(u64, TrackItem)> = None;
        let mut eq_changed = false;

        let root_bg = self.bg_root();
        let card_bg = self.bg_card();
        egui::CentralPanel::default()
            .frame(Frame::new().fill(root_bg).inner_margin(Margin::symmetric(28, 22)))
            .show(ctx, |ui| {
                // Clean header bar
                ui.horizontal(|ui| {
                    let heading = match &self.active_tab {
                        Tab::Search => "Поиск".to_string(),
                        Tab::Liked => "Коллекция".to_string(),
                        Tab::History => "Недавно прослушано".to_string(),
                        Tab::Playlist(_, title) => title.clone(),
                        Tab::Account => "Аккаунт, эквалайзер и кэш".to_string(),
                        _ => String::new(),
                    };
                    ui.label(RichText::new(heading).size(26.0).strong().color(Color32::WHITE));

                    if let Tab::Playlist(kind, _) = self.active_tab {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let del_btn = egui::Button::new(
                                RichText::new("Удалить плейлист")
                                    .size(12.0)
                                    .color(Color32::from_rgb(0xFF, 0x7A, 0x7A)),
                            )
                            .fill(BG_CARD)
                            .corner_radius(CornerRadius::same(16))
                            .min_size(Vec2::new(136.0, 30.0));
                            if ui.add(del_btn).clicked() {
                                do_delete_playlist = Some(kind);
                            }
                        });
                    }

                    if self.active_tab == Tab::Search {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let s_btn = egui::Button::new(
                                RichText::new("Найти").color(Color32::BLACK).strong(),
                            )
                            .fill(ACCENT)
                            .corner_radius(CornerRadius::same(18))
                            .min_size(Vec2::new(82.0, 34.0));
                            if ui.add(s_btn).clicked() {
                                do_search = true;
                            }
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .hint_text("Трек, исполнитель, альбом...")
                                    .desired_width(280.0)
                                    .margin(Margin::symmetric(12, 8)),
                            );
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                do_search = true;
                            }
                        });
                    }
                });

                ui.add_space(16.0);

                if self.active_tab == Tab::Account {
                    if let Some(acc) = self.account.clone() {
                        let cache_mb = self.cache.total_bytes() as f64 / (1024.0 * 1024.0);
                        let cache_count = self.cache.file_count();
                        let card_w = (ui.available_width() - 24.0).clamp(420.0, 620.0);

                        egui::ScrollArea::vertical()
                            .id_salt("settings_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                Frame::new()
                                    .fill(card_bg)
                                    .corner_radius(CornerRadius::same(14))
                                    .inner_margin(Margin::same(20))
                                    .show(ui, |ui| {
                                        ui.set_width(card_w);
                                        ui.label(
                                            RichText::new(&acc.display_name)
                                                .size(20.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(format!("Логин: {}", acc.login))
                                                .color(TEXT_MUTED),
                                        );
                                        ui.label(
                                            RichText::new(format!("UID: {}", acc.uid))
                                                .color(TEXT_MUTED),
                                        );
                                        ui.label(
                                            RichText::new(if acc.has_plus {
                                                "Подписка Плюс: активна"
                                            } else {
                                                "Подписка Плюс: нет"
                                            })
                                            .color(if acc.has_plus {
                                                Color32::from_rgb(0xB8, 0x8C, 0xFF)
                                            } else {
                                                TEXT_MUTED
                                            }),
                                        );
                                        ui.add_space(12.0);
                                        ui.separator();
                                        ui.add_space(10.0);
                                        ui.label(
                                            RichText::new("Кэш треков (лимит 500 МБ)")
                                                .strong()
                                                .color(TEXT_PRIMARY),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Файлов: {cache_count}  •  Занято: {cache_mb:.1} МБ"
                                            ))
                                            .color(TEXT_MUTED),
                                        );
                                        ui.add_space(10.0);
                                        ui.horizontal(|ui| {
                                            let c_btn = egui::Button::new("Очистить кэш")
                                                .fill(BG_HOVER)
                                                .corner_radius(CornerRadius::same(16))
                                                .min_size(Vec2::new(130.0, 32.0));
                                            if ui.add(c_btn).clicked() {
                                                do_clear_cache = true;
                                            }
                                            let o_btn = egui::Button::new(
                                                RichText::new("Выйти")
                                                    .color(Color32::from_rgb(0xFF, 0x7A, 0x7A)),
                                            )
                                            .fill(BG_HOVER)
                                            .corner_radius(CornerRadius::same(16))
                                            .min_size(Vec2::new(100.0, 32.0));
                                            if ui.add(o_btn).clicked() {
                                                do_logout = true;
                                            }
                                        });
                                    });

                                ui.add_space(14.0);

                                // Custom-painted 10-band Equalizer card
                                Frame::new()
                                    .fill(card_bg)
                                    .corner_radius(CornerRadius::same(14))
                                    .inner_margin(Margin::same(20))
                                    .show(ui, |ui| {
                                        ui.set_width(card_w);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Эквалайзер (10 полос)")
                                                    .size(16.0)
                                                    .strong()
                                                    .color(TEXT_PRIMARY),
                                            );
                                            ui.add_space(12.0);
                                            if ui
                                                .checkbox(&mut self.cfg.eq_enabled, "Включить")
                                                .changed()
                                            {
                                                eq_changed = true;
                                            }
                                        });
                                        ui.add_space(10.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for (name, preset) in EQ_PRESETS {
                                                let active = self.cfg.eq_enabled
                                                    && self
                                                        .cfg
                                                        .eq_bands
                                                        .iter()
                                                        .zip(preset.iter())
                                                        .all(|(a, b)| (a - b).abs() < 0.1);
                                                let btn = egui::Button::new(
                                                    RichText::new(name).size(12.0).color(
                                                        if active {
                                                            Color32::BLACK
                                                        } else {
                                                            TEXT_SECONDARY
                                                        },
                                                    ),
                                                )
                                                .fill(if active { ACCENT } else { BG_HOVER })
                                                .corner_radius(CornerRadius::same(12))
                                                .min_size(Vec2::new(58.0, 26.0));
                                                if ui.add(btn).clicked() {
                                                    self.cfg.eq_bands = preset;
                                                    self.cfg.eq_enabled = true;
                                                    eq_changed = true;
                                                }
                                            }
                                        });
                                        ui.add_space(14.0);

                                        let grid_h = 156.0_f32;
                                        let (eq_rect, _) = ui.allocate_exact_size(
                                            Vec2::new(card_w, grid_h),
                                            Sense::hover(),
                                        );
                                        let col_w = eq_rect.width() / 10.0;
                                        let tr_top = eq_rect.top() + 20.0;
                                        let tr_bot = eq_rect.bottom() - 24.0;
                                        let tr_mid = (tr_top + tr_bot) * 0.5;
                                        let tr_h = tr_bot - tr_top;

                                        ui.painter().line_segment(
                                            [
                                                pos2(eq_rect.left() + 8.0, tr_mid),
                                                pos2(eq_rect.right() - 8.0, tr_mid),
                                            ],
                                            Stroke::new(1.0_f32, Color32::from_rgb(0x2C, 0x2C, 0x35)),
                                        );

                                        for i in 0..10 {
                                            let cx = eq_rect.left() + col_w * (i as f32 + 0.5);
                                            let val = self.cfg.eq_bands[i].clamp(-12.0, 12.0);
                                            let norm = (val + 12.0) / 24.0;
                                            let knob_y = tr_bot - norm * tr_h;

                                            let tr = Rect::from_center_size(
                                                pos2(cx, tr_mid),
                                                Vec2::new(4.0, tr_h),
                                            );
                                            let hit = Rect::from_center_size(
                                                pos2(cx, tr_mid),
                                                Vec2::new((col_w - 6.0).max(20.0), tr_h + 16.0),
                                            );
                                            let resp = ui.interact(
                                                hit,
                                                ui.id().with(("eq_band", i)),
                                                Sense::click_and_drag(),
                                            );
                                            if resp.hovered() || resp.dragged() {
                                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                            }
                                            if resp.clicked() || resp.dragged() {
                                                if let Some(p) = resp.interact_pointer_pos() {
                                                    let ratio = ((tr_bot - p.y) / tr_h).clamp(0.0, 1.0);
                                                    let new_db = (ratio * 24.0 - 12.0).round();
                                                    if (new_db - self.cfg.eq_bands[i]).abs() >= 0.5 {
                                                        self.cfg.eq_bands[i] = new_db;
                                                        self.cfg.eq_enabled = true;
                                                        eq_changed = true;
                                                    }
                                                }
                                            }

                                            ui.painter().text(
                                                pos2(cx, eq_rect.top() + 8.0),
                                                Align2::CENTER_CENTER,
                                                format!("{:+.0}", val),
                                                FontId::proportional(10.5),
                                                if self.cfg.eq_enabled && val.abs() >= 0.5 {
                                                    ACCENT
                                                } else {
                                                    TEXT_MUTED
                                                },
                                            );

                                            ui.painter().rect_filled(
                                                tr,
                                                CornerRadius::same(2),
                                                BG_HOVER,
                                            );

                                            let (y0, y1) = if knob_y <= tr_mid {
                                                (knob_y, tr_mid)
                                            } else {
                                                (tr_mid, knob_y)
                                            };
                                            if (y1 - y0) > 1.0 {
                                                let fill = Rect::from_min_max(
                                                    pos2(cx - 2.0, y0),
                                                    pos2(cx + 2.0, y1),
                                                );
                                                ui.painter().rect_filled(
                                                    fill,
                                                    CornerRadius::same(2),
                                                    if self.cfg.eq_enabled {
                                                        ACCENT
                                                    } else {
                                                        TEXT_MUTED
                                                    },
                                                );
                                            }

                                            ui.painter().circle_filled(
                                                pos2(cx, knob_y),
                                                if resp.hovered() || resp.dragged() {
                                                    6.5
                                                } else {
                                                    5.0
                                                },
                                                if self.cfg.eq_enabled {
                                                    Color32::WHITE
                                                } else {
                                                    TEXT_SECONDARY
                                                },
                                            );

                                            ui.painter().text(
                                                pos2(cx, eq_rect.bottom() - 8.0),
                                                Align2::CENTER_CENTER,
                                                EQ_LABELS[i],
                                                FontId::proportional(11.0),
                                                TEXT_SECONDARY,
                                            );
                                        }
                                    });

                                self.draw_settings_extra(ui, card_w);
                                ui.add_space(20.0);
                            });
                    }
                    if eq_changed {
                        self.audio.set_eq(self.cfg.eq_enabled, self.cfg.eq_bands);
                        self.cfg.save();
                    }
                    if do_clear_cache {
                        self.cache.clear();
                        self.set_status("Кэш треков очищен", false);
                    }
                    if do_logout {
                        self.logout();
                    }
                    return;
                }

                if self.busy {
                    ui.label(RichText::new("Загрузка...").color(TEXT_MUTED));
                    return;
                }

                let tracks: Vec<TrackItem> = if self.active_tab == Tab::History {
                    self.cfg
                        .recent_tracks
                        .iter()
                        .map(|h| TrackItem {
                            id: h.id.clone(),
                            title: h.title.clone(),
                            artists: h.artists.clone(),
                            album: h.album.clone(),
                            album_id: h.album_id.clone(),
                            cover_uri: h.cover_uri.clone(),
                            duration_ms: h.duration_ms,
                            available: true,
                            local_path: h.local_path.clone(),
                        })
                        .collect()
                } else {
                    self.tracks.clone()
                };
                if tracks.is_empty() {
                    ui.label(
                        RichText::new("Здесь пока пусто. Попробуйте поиск или выберите плейлист.")
                            .color(TEXT_MUTED),
                    );
                    return;
                }

                let current_id = self.current_track.as_ref().map(|t| t.id.clone());
                let playlists_snap = self.playlists.clone();
                let row_w = ui.available_width() - 12.0;
                let mut open_artist: Option<ArtistItem> = None;
                let mut open_album: Option<AlbumItem> = None;

                egui::ScrollArea::vertical().show(ui, |ui| {
                    if self.active_tab == Tab::Search && (!self.search_artists.is_empty() || !self.search_albums.is_empty()) {
                        if !self.search_artists.is_empty() {
                            ui.label(RichText::new("Исполнители").size(12.5).color(TEXT_MUTED));
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for a in self.search_artists.clone() {
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(&a.name).size(12.5))
                                                .fill(BG_CARD)
                                                .corner_radius(CornerRadius::same(14)),
                                        )
                                        .clicked()
                                    {
                                        open_artist = Some(a);
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        }
                        if !self.search_albums.is_empty() {
                            ui.label(RichText::new("Альбомы").size(12.5).color(TEXT_MUTED));
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for al in self.search_albums.clone() {
                                    let label = if let Some(y) = al.year {
                                        format!("{} ({y})", truncate_chars(&al.title, 22))
                                    } else {
                                        truncate_chars(&al.title, 26)
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(label).size(12.0))
                                                .fill(BG_CARD)
                                                .corner_radius(CornerRadius::same(12)),
                                        )
                                        .clicked()
                                    {
                                        open_album = Some(al);
                                    }
                                }
                            });
                            ui.add_space(12.0);
                        }
                    }

                    for (idx, t) in tracks.iter().enumerate() {
                        let cover_url = t.cover_url("100x100");
                        let is_current = current_id.as_deref() == Some(t.id.as_str());
                        let is_liked = self.liked_ids.contains(&t.id);
                        let tex = cover_url.as_ref().and_then(|u| self.covers.get(u));
                        let (clicked, liked_clicked, menu_resp, _row_resp) =
                            draw_track_row_ctx(ui, t, tex, is_current, is_liked, row_w);
                        if ui.is_rect_visible(_row_resp.rect) {
                            if let Some(ref url) = cover_url {
                                self.ensure_cover(url);
                            }
                        }
                        if clicked {
                            play_idx = Some(idx);
                        }
                        if liked_clicked {
                            like_id = Some(t.id.clone());
                        }
                        if menu_resp.clicked() {
                            let popup_id = ui.make_persistent_id(("track_menu_popup", &t.id, idx));
                            ui.memory_mut(|mem| mem.toggle_popup(popup_id));
                        }
                        let popup_id = ui.make_persistent_id(("track_menu_popup", &t.id, idx));
                        egui::popup::popup_below_widget(
                            ui,
                            popup_id,
                            &menu_resp,
                            egui::PopupCloseBehavior::CloseOnClickOutside,
                            |ui| {
                                ui.set_min_width(184.0);
                                if menu_row_btn(ui, if is_liked { "Убрать из коллекции" } else { "В коллекцию" }) {
                                    like_id = Some(t.id.clone());
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                                if !playlists_snap.is_empty() && t.local_path.is_none() {
                                    ui.add_space(2.0);
                                    ui.painter().line_segment(
                                        [
                                            pos2(ui.available_rect_before_wrap().left() + 6.0, ui.cursor().top()),
                                            pos2(ui.available_rect_before_wrap().right() - 6.0, ui.cursor().top()),
                                        ],
                                        Stroke::new(1.0_f32, HAIRLINE),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(RichText::new("  В плейлист").size(11.0).color(TEXT_MUTED));
                                    for pl in &playlists_snap {
                                        if menu_row_btn(ui, &pl.title) {
                                            do_add_to_playlist = Some((pl.kind, t.clone()));
                                            ui.memory_mut(|mem| mem.close_popup());
                                        }
                                    }
                                }
                            },
                        );
                    }
                });
                if let Some(a) = open_artist {
                    self.load_artist(a);
                }
                if let Some(al) = open_album {
                    self.load_album(al);
                }
            });

        if do_search {
            self.run_search();
        }
        if let Some(kind) = do_delete_playlist {
            self.delete_playlist(kind);
        }
        if let Some((kind, track)) = do_add_to_playlist {
            self.add_track_to_playlist(kind, &track);
        }
        if do_clear_cache {
            self.cache.clear();
            self.set_status("Кэш треков очищен", false);
        }
        if do_logout {
            self.logout();
        }
        if let Some(idx) = play_idx {
            let list = if self.active_tab == Tab::History {
                self.cfg
                    .recent_tracks
                    .iter()
                    .map(|h| TrackItem {
                        id: h.id.clone(),
                        title: h.title.clone(),
                        artists: h.artists.clone(),
                        album: h.album.clone(),
                        album_id: h.album_id.clone(),
                        cover_uri: h.cover_uri.clone(),
                        duration_ms: h.duration_ms,
                        available: true,
                        local_path: h.local_path.clone(),
                    })
                    .collect()
            } else {
                self.tracks.clone()
            };
            self.play_from_list(list, idx, false);
        }
        if let Some(id) = like_id {
            self.toggle_like(id);
        }
    }

    fn draw_player_bar(&mut self, ctx: &egui::Context) {
        let snap = self.audio.snapshot();
        let cur_track = self.current_track.clone();
        let cur_cover = cur_track.as_ref().and_then(|t| t.cover_url("200x200"));
        if let Some(ref url) = cur_cover {
            self.ensure_cover(url);
        }
        let is_liked = cur_track
            .as_ref()
            .map(|t| self.liked_ids.contains(&t.id))
            .unwrap_or(false);

        let mut seek_target: Option<Duration> = None;
        let mut do_prev = false;
        let mut do_toggle = false;
        let mut do_next = false;
        let mut do_like: Option<String> = None;
        let mut do_toggle_queue = false;
        let mut do_toggle_lyrics = false;
        let mut do_toggle_mute = false;
        let mut new_volume: Option<f32> = None;

        let bar_bg = self.bg_bar();
        egui::TopBottomPanel::bottom("player_bar")
            .exact_height(76.0)
            .frame(
                Frame::new()
                    .fill(bar_bg)
                    .inner_margin(Margin::symmetric(20, 10)),
            )
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();
                // Single subtle top hairline divider (no white frame around the bar)
                ui.painter().line_segment(
                    [
                        pos2(full_rect.left() - 20.0, full_rect.top() - 9.5),
                        pos2(full_rect.right() + 20.0, full_rect.top() - 9.5),
                    ],
                    Stroke::new(1.0_f32, HAIRLINE),
                );
                let left_w = (full_rect.width() * 0.24).clamp(150.0, 290.0);
                let right_w = (full_rect.width() * 0.30).clamp(210.0, 300.0);
                let center_rect = Rect::from_min_max(
                    pos2(full_rect.left() + left_w, full_rect.top()),
                    pos2(full_rect.right() - right_w, full_rect.bottom()),
                );

                // --- LEFT: Cover + title + artist ---
                let left_rect = Rect::from_min_max(
                    full_rect.min,
                    pos2(full_rect.left() + left_w - 12.0, full_rect.bottom()),
                );
                let cover_rect = Rect::from_min_size(
                    pos2(left_rect.left(), left_rect.center().y - 24.0),
                    Vec2::splat(48.0),
                );
                if let Some(tex) = cur_cover.as_ref().and_then(|u| self.covers.get(u)) {
                    ui.painter().image(
                        tex.id(),
                        cover_rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    ui.painter().rect_filled(cover_rect, CornerRadius::same(8), BG_CARD);
                }
                let text_x = cover_rect.right() + 12.0;
                let max_chars = (((left_rect.right() - text_x) / 7.2).max(12.0)) as usize;
                if let Some(ref t) = cur_track {
                    ui.painter().text(
                        pos2(text_x, left_rect.center().y - 8.0),
                        Align2::LEFT_CENTER,
                        truncate_chars(&t.title, max_chars),
                        FontId::proportional(13.5),
                        TEXT_PRIMARY,
                    );
                    ui.painter().text(
                        pos2(text_x, left_rect.center().y + 9.0),
                        Align2::LEFT_CENTER,
                        truncate_chars(&t.artists, max_chars),
                        FontId::proportional(12.0),
                        TEXT_MUTED,
                    );
                } else {
                    ui.painter().text(
                        pos2(text_x, left_rect.center().y),
                        Align2::LEFT_CENTER,
                        "Ничего не играет",
                        FontId::proportional(13.0),
                        TEXT_MUTED,
                    );
                }

                // --- CENTER: Truly centered transport + seek bar ---
                let cx = center_rect.center().x;
                let btn_y = center_rect.top() + 18.0;

                let prev_rect = Rect::from_center_size(pos2(cx - 46.0, btn_y), Vec2::splat(30.0));
                let play_rect = Rect::from_center_size(pos2(cx, btn_y), Vec2::splat(34.0));
                let next_rect = Rect::from_center_size(pos2(cx + 46.0, btn_y), Vec2::splat(30.0));

                let prev_resp = ui.interact(prev_rect, ui.id().with("bar_prev"), Sense::click());
                let play_resp = ui.interact(play_rect, ui.id().with("bar_play"), Sense::click());
                let next_resp = ui.interact(next_rect, ui.id().with("bar_next"), Sense::click());

                if prev_resp.hovered() || play_resp.hovered() || next_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if prev_resp.hovered() {
                    ui.painter().circle_filled(prev_rect.center(), 15.0, BG_HOVER);
                }
                if next_resp.hovered() {
                    ui.painter().circle_filled(next_rect.center(), 15.0, BG_HOVER);
                }
                icons::paint(
                    ui.painter(),
                    prev_rect.shrink(7.0),
                    Icon::Prev,
                    if prev_resp.hovered() { TEXT_PRIMARY } else { TEXT_SECONDARY },
                );
                let play_bg = if play_resp.hovered() {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(0xE8, 0xE8, 0xEE)
                };
                ui.painter().circle_filled(play_rect.center(), 17.0, play_bg);
                icons::paint(
                    ui.painter(),
                    play_rect.shrink(9.0),
                    if snap.is_playing && !snap.is_paused {
                        Icon::Pause
                    } else {
                        Icon::Play
                    },
                    Color32::BLACK,
                );
                icons::paint(
                    ui.painter(),
                    next_rect.shrink(7.0),
                    Icon::Next,
                    if next_resp.hovered() { TEXT_PRIMARY } else { TEXT_SECONDARY },
                );
                if prev_resp.clicked() {
                    do_prev = true;
                }
                if play_resp.clicked() {
                    do_toggle = true;
                }
                if next_resp.clicked() {
                    do_next = true;
                }

                // Seek bar row centered beneath transport
                let elapsed = self.elapsed_duration();
                let total = cur_track
                    .as_ref()
                    .map(|t| Duration::from_millis(t.duration_ms))
                    .unwrap_or(Duration::ZERO);
                let frac = if total.as_secs_f32() > 0.0 {
                    (elapsed.as_secs_f32() / total.as_secs_f32()).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let bar_y = center_rect.bottom() - 10.0;
                let bar_w = (center_rect.width() - 96.0).clamp(160.0, 440.0);
                let tr = Rect::from_center_size(pos2(cx, bar_y), Vec2::new(bar_w, 4.0));
                let hit = Rect::from_center_size(pos2(cx, bar_y), Vec2::new(bar_w, 16.0));
                let seek_resp = ui.interact(hit, ui.id().with("bar_seek"), Sense::click_and_drag());
                if total.as_secs_f32() > 0.0 && seek_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                ui.painter().text(
                    pos2(tr.left() - 10.0, bar_y),
                    Align2::RIGHT_CENTER,
                    format_duration(elapsed),
                    FontId::proportional(11.0),
                    TEXT_MUTED,
                );
                ui.painter().rect_filled(tr, CornerRadius::same(2), BG_HOVER);
                if frac > 0.0 {
                    let fill = Rect::from_min_size(tr.min, Vec2::new(bar_w * frac, 4.0));
                    ui.painter().rect_filled(fill, CornerRadius::same(2), ACCENT);
                }
                if total.as_secs_f32() > 0.0 && (seek_resp.hovered() || seek_resp.dragged()) {
                    ui.painter().circle_filled(
                        pos2(tr.left() + bar_w * frac, bar_y),
                        5.5,
                        Color32::WHITE,
                    );
                }
                if total.as_secs_f32() > 0.0 && (seek_resp.clicked() || seek_resp.drag_stopped()) {
                    if let Some(p) = seek_resp.interact_pointer_pos() {
                        let ratio = ((p.x - tr.left()) / bar_w).clamp(0.0, 1.0);
                        seek_target = Some(Duration::from_secs_f32(total.as_secs_f32() * ratio));
                    }
                }
                ui.painter().text(
                    pos2(tr.right() + 10.0, bar_y),
                    Align2::LEFT_CENTER,
                    format_duration(total),
                    FontId::proportional(11.0),
                    TEXT_MUTED,
                );

                // --- RIGHT: Shuffle + Repeat + Like + Lyrics + Queue + Mute + custom sleek volume bar ---
                let ry = full_rect.center().y;
                let vol_w = if right_w < 245.0 { 62.0 } else { 84.0 };
                let pct_x = full_rect.right();
                let vol_tr = Rect::from_min_max(
                    pos2(pct_x - 36.0 - vol_w, ry - 2.0),
                    pos2(pct_x - 36.0, ry + 2.0),
                );
                let vol_hit = vol_tr.expand2(Vec2::new(4.0, 10.0));
                let vol_resp = ui.interact(vol_hit, ui.id().with("bar_vol"), Sense::click_and_drag());
                if vol_resp.hovered() || vol_resp.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let vol = self.cfg.volume.clamp(0.0, 1.0);
                ui.painter().rect_filled(vol_tr, CornerRadius::same(2), BG_HOVER);
                if vol > 0.001 {
                    let vfill = Rect::from_min_size(vol_tr.min, Vec2::new(vol_w * vol, 4.0));
                    ui.painter().rect_filled(vfill, CornerRadius::same(2), TEXT_PRIMARY);
                }
                if vol_resp.hovered() || vol_resp.dragged() {
                    ui.painter().circle_filled(
                        pos2(vol_tr.left() + vol_w * vol, ry),
                        5.0,
                        Color32::WHITE,
                    );
                }
                if vol_resp.clicked() || vol_resp.dragged() {
                    if let Some(p) = vol_resp.interact_pointer_pos() {
                        let v = ((p.x - vol_tr.left()) / vol_w).clamp(0.0, 1.0);
                        new_volume = Some(v);
                    }
                }
                ui.painter().text(
                    pos2(pct_x, ry),
                    Align2::RIGHT_CENTER,
                    format!("{}%", (vol * 100.0).round() as u32),
                    FontId::proportional(11.0),
                    TEXT_MUTED,
                );

                // Mute button
                let mute_rect = Rect::from_center_size(pos2(vol_tr.left() - 20.0, ry), Vec2::splat(28.0));
                let mute_resp = ui.interact(mute_rect, ui.id().with("bar_mute"), Sense::click());
                if mute_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().circle_filled(mute_rect.center(), 14.0, BG_HOVER);
                }
                let vol_icon = if vol <= 0.001 {
                    Icon::VolumeMute
                } else if vol < 0.5 {
                    Icon::VolumeLow
                } else {
                    Icon::VolumeHigh
                };
                icons::paint(
                    ui.painter(),
                    mute_rect.shrink(6.0),
                    vol_icon,
                    if mute_resp.hovered() { TEXT_PRIMARY } else { TEXT_SECONDARY },
                );
                if mute_resp.clicked() {
                    do_toggle_mute = true;
                }

                // Queue / Lyrics / Like buttons
                let q_rect = Rect::from_center_size(pos2(mute_rect.left() - 24.0, ry), Vec2::splat(26.0));
                let q_resp = ui.interact(q_rect, ui.id().with("bar_q"), Sense::click());
                if q_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().circle_filled(q_rect.center(), 13.0, BG_HOVER);
                }
                icons::paint(
                    ui.painter(),
                    q_rect.shrink(5.5),
                    Icon::Queue,
                    if self.active_tab == Tab::Queue { ACCENT } else { TEXT_MUTED },
                );
                if q_resp.clicked() {
                    do_toggle_queue = true;
                }

                let l_rect = Rect::from_center_size(pos2(q_rect.left() - 16.0, ry), Vec2::splat(26.0));
                let l_resp = ui.interact(l_rect, ui.id().with("bar_lyrics"), Sense::click());
                if l_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().circle_filled(l_rect.center(), 13.0, BG_HOVER);
                }
                icons::paint(
                    ui.painter(),
                    l_rect.shrink(5.5),
                    Icon::Lyrics,
                    if self.active_tab == Tab::Lyrics { ACCENT } else { TEXT_MUTED },
                );
                if l_resp.clicked() {
                    do_toggle_lyrics = true;
                }

                if let Some(ref t) = cur_track {
                    let h_rect = Rect::from_center_size(pos2(l_rect.left() - 16.0, ry), Vec2::splat(26.0));
                    let h_resp = ui.interact(h_rect, ui.id().with("bar_heart"), Sense::click());
                    if h_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter().circle_filled(h_rect.center(), 13.0, BG_HOVER);
                    }
                    icons::paint(
                        ui.painter(),
                        h_rect.shrink(5.5),
                        if is_liked { Icon::HeartFilled } else { Icon::Heart },
                        if is_liked { ACCENT } else { TEXT_MUTED },
                    );
                    if h_resp.clicked() {
                        do_like = Some(t.id.clone());
                    }
                }

                // Shuffle & Repeat vector icons with tooltips
                let sh_rect = Rect::from_center_size(pos2(cx - 78.0, btn_y), Vec2::splat(26.0));
                let sh_resp = ui
                    .interact(sh_rect, ui.id().with("bar_shuffle"), Sense::click())
                    .on_hover_text(if self.cfg.shuffle {
                        "Перемешивание: вкл"
                    } else {
                        "Перемешивание: выкл"
                    });
                if sh_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().circle_filled(sh_rect.center(), 13.0, BG_HOVER);
                }
                icons::paint(
                    ui.painter(),
                    sh_rect.shrink(6.0),
                    Icon::ShuffleCross,
                    if self.cfg.shuffle { ACCENT } else { TEXT_MUTED },
                );
                if sh_resp.clicked() {
                    self.cfg.shuffle = !self.cfg.shuffle;
                    self.cfg.save();
                }

                let (rp_icon, rp_col, rp_tip) = match self.cfg.repeat_mode {
                    RepeatMode::Off => (Icon::Repeat, TEXT_MUTED, "Повтор: выкл"),
                    RepeatMode::All => (Icon::Repeat, ACCENT, "Повтор: вся очередь"),
                    RepeatMode::One => (Icon::RepeatOne, ACCENT, "Повтор: один трек"),
                };
                let rp_rect = Rect::from_center_size(pos2(cx + 78.0, btn_y), Vec2::splat(26.0));
                let rp_resp = ui
                    .interact(rp_rect, ui.id().with("bar_repeat"), Sense::click())
                    .on_hover_text(rp_tip);
                if rp_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().circle_filled(rp_rect.center(), 13.0, BG_HOVER);
                }
                icons::paint(ui.painter(), rp_rect.shrink(6.0), rp_icon, rp_col);
                if rp_resp.clicked() {
                    self.cfg.repeat_mode = match self.cfg.repeat_mode {
                        RepeatMode::Off => RepeatMode::All,
                        RepeatMode::All => RepeatMode::One,
                        RepeatMode::One => RepeatMode::Off,
                    };
                    self.cfg.save();
                }
            });

        if do_prev {
            self.play_prev();
        }
        if do_toggle {
            self.toggle_play_pause();
        }
        if do_next {
            self.play_next(true);
        }
        if let Some(id) = do_like {
            self.toggle_like(id);
        }
        if do_toggle_mute {
            if self.cfg.volume > 0.001 {
                self.last_nonzero_volume = self.cfg.volume;
                new_volume = Some(0.0);
            } else {
                new_volume = Some(self.last_nonzero_volume.max(0.25));
            }
        }
        if let Some(v) = new_volume {
            self.cfg.volume = v;
            if v > 0.01 {
                self.last_nonzero_volume = v;
            }
            self.audio.set_volume(v);
            self.cfg.save();
        }
        if do_toggle_lyrics {
            self.active_tab = if self.active_tab == Tab::Lyrics {
                Tab::Wave
            } else {
                Tab::Lyrics
            };
            if let Some(t) = self.current_track.clone() {
                self.ensure_lyrics(&t);
            }
        }
        if do_toggle_queue {
            self.active_tab = if self.active_tab == Tab::Queue {
                Tab::Wave
            } else {
                Tab::Queue
            };
        }
        if let Some(pos) = seek_target {
            self.seek_to(pos);
        }
    }
}

impl eframe::App for NativeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ensure_smtc();
        self.poll_events(ctx);

        // In-window keyboard shortcuts (disabled while typing inside text inputs)
        if self.account.is_some() && !ctx.wants_keyboard_input() {
            let (space, left, right, up, down, mute, ctrl_f) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Space),
                    i.key_pressed(egui::Key::ArrowLeft),
                    i.key_pressed(egui::Key::ArrowRight),
                    i.key_pressed(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::M),
                    i.modifiers.ctrl && i.key_pressed(egui::Key::F),
                )
            });
            if space {
                self.toggle_play_pause();
            }
            if left {
                let cur = self.elapsed_duration();
                self.seek_to(cur.saturating_sub(Duration::from_secs(5)));
            }
            if right {
                let cur = self.elapsed_duration();
                let max_d = self
                    .current_track
                    .as_ref()
                    .map(|t| Duration::from_millis(t.duration_ms))
                    .unwrap_or(cur);
                self.seek_to((cur + Duration::from_secs(5)).min(max_d));
            }
            if up || down {
                let delta = if up { 0.05 } else { -0.05 };
                let v = (self.cfg.volume + delta).clamp(0.0, 1.0);
                self.cfg.volume = v;
                if v > 0.01 {
                    self.last_nonzero_volume = v;
                }
                self.audio.set_volume(v);
                self.cfg.save();
            }
            if mute {
                if self.cfg.volume > 0.001 {
                    self.last_nonzero_volume = self.cfg.volume;
                    self.cfg.volume = 0.0;
                } else {
                    self.cfg.volume = self.last_nonzero_volume.max(0.25);
                }
                self.audio.set_volume(self.cfg.volume);
                self.cfg.save();
            }
            if ctrl_f {
                self.active_tab = Tab::Search;
            }
        }

        let snap = self.audio.snapshot();
        if snap.is_playing && self.last_smtc_sync.elapsed() >= Duration::from_secs(2) {
            self.sync_smtc_playback();
        }

        let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false)) || self.window_hidden;
        let interval = if is_minimized {
            Duration::from_millis(750)
        } else if self.active_tab == Tab::Wave {
            Duration::from_millis(60)
        } else if snap.is_playing {
            Duration::from_millis(200)
        } else {
            Duration::from_millis(500)
        };
        ctx.request_repaint_after(interval);

        if self.account.is_none() {
            self.draw_login(ctx);
        } else {
            self.draw_sidebar(ctx);
            if self.active_tab != Tab::Wave {
                self.draw_player_bar(ctx);
            }
            match self.active_tab {
                Tab::Wave => self.draw_wave_hero(ctx),
                Tab::Lyrics => self.draw_lyrics_split(ctx),
                Tab::Queue => self.draw_queue_split(ctx),
                _ => self.draw_list_view(ctx),
            }
        }
    }
}

#[allow(dead_code)]
fn circle_icon_btn(ui: &mut egui::Ui, size: f32, icon: Icon, filled: bool, color: Color32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if filled {
        if resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xEC, 0xEC, 0xF2)
        }
    } else if resp.hovered() {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter().circle_filled(rect.center(), size * 0.5, bg);
    }
    icons::paint(ui.painter(), rect.shrink(size * 0.28), icon, color);
    resp.clicked()
}

fn menu_row_btn(ui: &mut egui::Ui, label: &str) -> bool {
    let w = ui.available_width().max(168.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(rect, CornerRadius::same(6), BG_HOVER);
    }
    ui.painter().text(
        pos2(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        truncate_chars(label, 24),
        FontId::proportional(13.0),
        if resp.hovered() { Color32::WHITE } else { TEXT_PRIMARY },
    );
    resp.clicked()
}

fn draw_track_row(
    ui: &mut egui::Ui,
    t: &TrackItem,
    cover_tex: Option<&TextureHandle>,
    is_current: bool,
    is_liked: bool,
    width: f32,
) -> (bool, bool) {
    let (clicked, liked, _, _) = draw_track_row_ctx(ui, t, cover_tex, is_current, is_liked, width);
    (clicked, liked)
}

fn draw_track_row_ctx(
    ui: &mut egui::Ui,
    t: &TrackItem,
    cover_tex: Option<&TextureHandle>,
    is_current: bool,
    is_liked: bool,
    width: f32,
) -> (bool, bool, egui::Response, egui::Response) {
    let total_w = width.max(220.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 54.0), Sense::hover());

    let more_rect = Rect::from_center_size(pos2(rect.right() - 104.0, rect.center().y), Vec2::splat(28.0));
    let heart_rect = Rect::from_center_size(pos2(rect.right() - 72.0, rect.center().y), Vec2::splat(28.0));
    let play_rect = Rect::from_min_max(rect.min, pos2(more_rect.left() - 4.0, rect.bottom()));

    // Non-overlapping hitboxes so heart & ⋮ ALWAYS receive clicks cleanly!
    let row_resp = ui.interact(play_rect, ui.id().with(("row_play", &t.id, rect.top() as i32)), Sense::click());
    let more_resp = ui.interact(more_rect, ui.id().with(("row_more", &t.id, rect.top() as i32)), Sense::click());
    let heart_resp = ui.interact(heart_rect, ui.id().with(("row_like", &t.id, rect.top() as i32)), Sense::click());

    let any_hover = row_resp.hovered() || more_resp.hovered() || heart_resp.hovered();
    if any_hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let bg = if is_current {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
    } else if any_hover {
        Color32::from_rgba_unmultiplied(255, 255, 255, 14)
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    }

    let cover_rect = Rect::from_min_size(pos2(rect.left() + 8.0, rect.center().y - 20.0), Vec2::splat(40.0));
    if let Some(tex) = cover_tex {
        ui.painter().image(
            tex.id(),
            cover_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter().rect_filled(cover_rect, CornerRadius::same(6), BG_CARD);
    }
    if is_current {
        ui.painter().rect_filled(
            cover_rect,
            CornerRadius::same(6),
            Color32::from_rgba_unmultiplied(0, 0, 0, 120),
        );
        ui.painter().text(
            cover_rect.center(),
            Align2::CENTER_CENTER,
            "▶",
            FontId::proportional(14.0),
            ACCENT,
        );
    }

    let text_x = cover_rect.right() + 12.0;
    let max_chars = (((more_rect.left() - text_x - 8.0) / 7.2).max(12.0)) as usize;
    ui.painter().text(
        pos2(text_x, rect.center().y - 8.0),
        Align2::LEFT_CENTER,
        truncate_chars(&t.title, max_chars),
        FontId::proportional(13.5),
        if is_current { ACCENT } else { TEXT_PRIMARY },
    );
    ui.painter().text(
        pos2(text_x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        truncate_chars(&t.artists, max_chars),
        FontId::proportional(12.0),
        TEXT_MUTED,
    );

    if more_resp.hovered() {
        ui.painter().circle_filled(more_rect.center(), 14.0, BG_HOVER);
    }
    icons::paint(
        ui.painter(),
        more_rect.shrink(6.0),
        Icon::More,
        if more_resp.hovered() { Color32::WHITE } else { TEXT_SECONDARY },
    );

    let heart_col = if is_liked {
        ACCENT
    } else if heart_resp.hovered() {
        Color32::WHITE
    } else {
        TEXT_MUTED
    };
    if heart_resp.hovered() {
        ui.painter().circle_filled(heart_rect.center(), 14.0, BG_HOVER);
    }
    icons::paint(
        ui.painter(),
        heart_rect.shrink(6.0),
        if is_liked { Icon::HeartFilled } else { Icon::Heart },
        heart_col,
    );

    ui.painter().text(
        pos2(rect.right() - 12.0, rect.center().y),
        Align2::RIGHT_CENTER,
        t.duration_label(),
        FontId::proportional(12.0),
        TEXT_MUTED,
    );

    (
        row_resp.clicked() && t.available,
        heart_resp.clicked(),
        more_resp,
        row_resp,
    )
}

fn build_smooth_bg_texture(ctx: &egui::Context, base: Color32) -> TextureHandle {
    let w = 64usize;
    let h = 64usize;
    let mut pixels = Vec::with_capacity(w * h);

    // Heavily darkened ambient tone so white text always has strong contrast
    let tint_r = base.r() as f32 * 0.30;
    let tint_g = base.g() as f32 * 0.28;
    let tint_b = base.b() as f32 * 0.32;

    for y in 0..h {
        let ny = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w - 1) as f32;
            // Smooth dual-lobe radial gradient (GPU bilinearly filtered -> zero banding)
            let d1 = ((nx - 0.26).powi(2) + (ny - 0.42).powi(2)).sqrt();
            let d2 = ((nx - 0.78).powi(2) + (ny - 0.62).powi(2)).sqrt();
            let g1 = (1.0 - d1 * 1.15).clamp(0.0, 1.0).powf(2.1);
            let g2 = (1.0 - d2 * 1.30).clamp(0.0, 1.0).powf(2.4) * 0.55;
            let glow = (g1 + g2).clamp(0.0, 1.0);
            // Soft bottom vignette
            let vig = 1.0 - ((ny - 0.85).max(0.0) * 1.6).clamp(0.0, 0.35);

            let r = (17.0 + tint_r * glow) * vig;
            let g = (17.0 + tint_g * glow) * vig;
            let b = (20.0 + tint_b * glow) * vig;
            pixels.push(Color32::from_rgb(
                r.clamp(0.0, 255.0) as u8,
                g.clamp(0.0, 255.0) as u8,
                b.clamp(0.0, 255.0) as u8,
            ));
        }
    }

    let img = ColorImage {
        size: [w, h],
        pixels,
    };
    ctx.load_texture("ambient_bg", img, TextureOptions::LINEAR)
}

fn extract_ambient_color(img: &ColorImage) -> Color32 {
    let mut r_sum = 0u64;
    let mut g_sum = 0u64;
    let mut b_sum = 0u64;
    let mut weight_sum = 0u64;
    let step = (img.pixels.len() / 256).max(1);
    for px in img.pixels.iter().step_by(step) {
        let (r, g, b) = (px.r() as u64, px.g() as u64, px.b() as u64);
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let sat = max_c - min_c;
        let w = 1 + (sat * sat) / 255;
        r_sum += r * w;
        g_sum += g * w;
        b_sum += b * w;
        weight_sum += w;
    }
    if weight_sum == 0 {
        return Color32::from_rgb(0x28, 0x38, 0x95);
    }
    let mut r = (r_sum / weight_sum) as f32;
    let mut g = (g_sum / weight_sum) as f32;
    let mut b = (b_sum / weight_sum) as f32;
    // Cap luminance so bright yellow/white album art stays moody and readable
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if luma > 135.0 {
        let scale = 135.0 / luma;
        r *= scale;
        g *= scale;
        b *= scale;
    }
    Color32::from_rgb(r.clamp(18.0, 200.0) as u8, g.clamp(18.0, 190.0) as u8, b.clamp(24.0, 210.0) as u8)
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs();
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn install_fonts(ctx: &egui::Context) {
    #[cfg(windows)]
    let candidates: &[&str] = &[
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\tahoma.ttf",
    ];
    #[cfg(not(windows))]
    let candidates: &[&str] = &[
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "sys_ui".to_owned(),
                egui::FontData::from_owned(bytes).into(),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "sys_ui".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("sys_ui".to_owned());
            ctx.set_fonts(fonts);
            return;
        }
    }
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_ROOT;
    visuals.panel_fill = BG_SIDEBAR;
    visuals.widgets.inactive.bg_fill = BG_CARD;
    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::BLACK);
    ctx.set_visuals(visuals);
}

fn load_window_icon() -> Option<egui::IconData> {
    const PNG_BYTES: &[u8] = include_bytes!("../assets/icon_64.png");
    let img = image::load_from_memory(PNG_BYTES).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

#[cfg(windows)]
fn kill_other_instances() {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    let current_pid = std::process::id();
    let current_exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_default();

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap as isize == -1 {
            return;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                if entry.th32ProcessID != current_pid {
                    let end = entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_ascii_lowercase();
                    if name == "ryandexmusic.exe"
                        || name == "ryandex-native.exe"
                        || (!current_exe_name.is_empty() && name == current_exe_name)
                    {
                        let h = OpenProcess(PROCESS_TERMINATE, 0, entry.th32ProcessID);
                        if !h.is_null() {
                            let _ = TerminateProcess(h, 0);
                            let _ = CloseHandle(h);
                        }
                    }
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
}

#[cfg(target_os = "linux")]
fn kill_other_instances() {
    let current_pid = std::process::id();
    let current_exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
        .unwrap_or_default();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(pid_str) = file_name.to_str() else {
            continue;
        };
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };
        if pid == current_pid {
            continue;
        }
        let comm = std::fs::read_to_string(entry.path().join("comm"))
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let exe_name = std::fs::read_link(entry.path().join("exe"))
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()))
            .unwrap_or_default();
        let matches = |n: &str| {
            !n.is_empty()
                && (n == "ryandexmusic"
                    || n == "ryandex-native"
                    || (!current_exe_name.is_empty() && n == current_exe_name))
        };
        if matches(&comm) || matches(&exe_name) {
            let _ = std::process::Command::new("kill")
                .args(["-TERM", &pid.to_string()])
                .status();
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn kill_other_instances() {}

fn main() -> eframe::Result<()> {
    kill_other_instances();
    let cfg = NativeConfig::load();
    let win_w = cfg.window_width.unwrap_or(1180.0).max(860.0);
    let win_h = cfg.window_height.unwrap_or(760.0).max(580.0);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("RYandexMusic")
        .with_inner_size([win_w, win_h])
        .with_min_inner_size([860.0, 580.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "RYandexMusic",
        options,
        Box::new(|cc| Ok(Box::new(NativeApp::new(cc)))),
    )
}
