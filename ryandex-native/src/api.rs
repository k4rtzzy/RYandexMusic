use md5::{Digest, Md5};
use reqwest::blocking::Client;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue, USER_AGENT};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

pub const API_BASE: &str = "https://api.music.yandex.net";
const CLIENT_HEADER: &str = "YandexMusicDesktopAppWindows/5.133.2";
const DOWNLOAD_SALT: &str = "XGRlBW9FXlekgbPrRHuSiA";
pub const OAUTH_URL: &str = "https://oauth.yandex.ru/authorize?response_type=token&client_id=23cabbbdc6cd418abb4b39c32c41195d";
const DEVICE_CLIENT_ID: &str = "23cabbbdc6cd418abb4b39c32c41195d";
const DEVICE_CLIENT_SECRET: &str = "53bc75238f0c4d08a118e51fe9203300";

#[derive(Debug, Clone)]
pub struct DeviceCodeSession {
    pub device_code: String,
    pub user_code: String,
    pub verification_url: String,
    pub interval_sec: u64,
}

pub fn request_device_code() -> Result<DeviceCodeSession, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("HTTP error: {e}"))?;
    let resp = client
        .post("https://oauth.yandex.ru/device/code")
        .form(&[("client_id", DEVICE_CLIENT_ID)])
        .send()
        .map_err(|e| format!("Ошибка запроса кода: {e}"))?;
    let body: Value = resp
        .json()
        .map_err(|e| format!("Ошибка чтения ответа: {e}"))?;
    let device_code = body
        .get("device_code")
        .and_then(Value::as_str)
        .ok_or_else(|| "Не получен device_code".to_string())?
        .to_string();
    let user_code = body
        .get("user_code")
        .and_then(Value::as_str)
        .ok_or_else(|| "Не получен user_code".to_string())?
        .to_string();
    let verification_url = body
        .get("verification_url")
        .and_then(Value::as_str)
        .unwrap_or("https://ya.ru/device")
        .to_string();
    let interval_sec = body.get("interval").and_then(Value::as_u64).unwrap_or(5).max(2);
    Ok(DeviceCodeSession {
        device_code,
        user_code,
        verification_url,
        interval_sec,
    })
}

pub enum DevicePollResult {
    Pending,
    Token(String),
    Error(String),
}

pub fn poll_device_token(device_code: &str) -> DevicePollResult {
    let Ok(client) = Client::builder().timeout(Duration::from_secs(15)).build() else {
        return DevicePollResult::Error("HTTP error".to_string());
    };
    let resp = match client
        .post("https://oauth.yandex.ru/token")
        .form(&[
            ("grant_type", "device_code"),
            ("code", device_code),
            ("client_id", DEVICE_CLIENT_ID),
            ("client_secret", DEVICE_CLIENT_SECRET),
        ])
        .send()
    {
        Ok(r) => r,
        Err(e) => return DevicePollResult::Error(format!("Сеть: {e}")),
    };
    let Ok(body) = resp.json::<Value>() else {
        return DevicePollResult::Pending;
    };
    if let Some(tok) = body.get("access_token").and_then(Value::as_str) {
        return DevicePollResult::Token(tok.to_string());
    }
    if let Some(err) = body.get("error").and_then(Value::as_str) {
        if err == "authorization_pending" || err == "slow_down" {
            return DevicePollResult::Pending;
        }
        return DevicePollResult::Error(err.to_string());
    }
    DevicePollResult::Pending
}

#[derive(Debug, Clone)]
pub struct AccountInfo {
    pub uid: u64,
    pub login: String,
    pub display_name: String,
    pub has_plus: bool,
}

#[derive(Debug, Clone)]
pub struct TrackItem {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub album: String,
    pub album_id: Option<String>,
    pub cover_uri: Option<String>,
    pub duration_ms: u64,
    pub available: bool,
    pub local_path: Option<String>,
}

impl TrackItem {
    pub fn duration_label(&self) -> String {
        let secs = self.duration_ms / 1000;
        format!("{}:{:02}", secs / 60, secs % 60)
    }

    pub fn cover_url(&self, size: &str) -> Option<String> {
        let uri = self.cover_uri.as_deref()?;
        Some(format!("https://{}", uri.replace("%%", size)))
    }
}

#[derive(Debug, Clone)]
pub struct WaveBatch {
    pub batch_id: String,
    pub tracks: Vec<TrackItem>,
}

#[derive(Debug, Clone)]
pub struct WaveStation {
    pub id_type: String,
    pub tag: String,
    pub name: String,
    pub color_hex: Option<String>,
}

impl WaveStation {
    pub fn station_id(&self) -> String {
        format!("{}:{}", self.id_type, self.tag)
    }
}

#[derive(Debug, Clone)]
pub struct PlaylistSummary {
    pub kind: u64,
    pub title: String,
    pub track_count: u64,
}

#[derive(Debug, Clone)]
pub struct ArtistItem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct AlbumItem {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub year: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct SearchResults {
    pub tracks: Vec<TrackItem>,
    pub artists: Vec<ArtistItem>,
    pub albums: Vec<AlbumItem>,
}

#[derive(Clone)]
pub struct YandexMusicClient {
    http: Client,
    token: String,
}

/// Accepts either a raw OAuth token or a full redirect URL containing `#access_token=...` or `?access_token=...`.
pub fn extract_token_from_input(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Ok(parsed) = url::Url::parse(trimmed) {
        if let Some(frag) = parsed.fragment() {
            for pair in frag.split('&') {
                if let Some(val) = pair.strip_prefix("access_token=") {
                    if !val.is_empty() {
                        return val.to_string();
                    }
                }
            }
        }
        for (k, v) in parsed.query_pairs() {
            if k == "access_token" && !v.is_empty() {
                return v.into_owned();
            }
        }
    }
    trimmed.to_string()
}

impl YandexMusicClient {
    pub fn new(token: impl Into<String>) -> Result<Self, String> {
        let token = extract_token_from_input(&token.into());
        if token.is_empty() {
            return Err("Токен пустой".to_string());
        }
        let mut headers = HeaderMap::new();
        let auth_val = HeaderValue::from_str(&format!("OAuth {token}"))
            .map_err(|_| "Недопустимые символы в токене".to_string())?;
        headers.insert(AUTHORIZATION, auth_val);
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static("RYandexNative/0.1 (Windows)"),
        );
        headers.insert(
            "X-Yandex-Music-Client",
            HeaderValue::from_static(CLIENT_HEADER),
        );

        let http = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|e| format!("Ошибка инициализации HTTP: {e}"))?;

        Ok(Self { http, token })
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    fn get_json(&self, path: &str) -> Result<Value, String> {
        let url = format!("{API_BASE}{path}");
        let resp = self
            .http
            .get(&url)
            .send()
            .map_err(|e| format!("Сетевая ошибка: {e}"))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .map_err(|e| format!("Ошибка JSON ({status}): {e}"))?;
        if !status.is_success() {
            let msg = body
                .pointer("/error/message")
                .and_then(Value::as_str)
                .unwrap_or("ошибка API");
            return Err(format!("HTTP {status}: {msg}"));
        }
        Ok(body)
    }

    pub fn account_status(&self) -> Result<AccountInfo, String> {
        let body = self.get_json("/account/status")?;
        let account = body
            .pointer("/result/account")
            .ok_or_else(|| "Не найден раздел account в ответе".to_string())?;
        let uid = account
            .get("uid")
            .and_then(Value::as_u64)
            .ok_or_else(|| "Не удалось определить uid аккаунта".to_string())?;
        let login = account
            .get("login")
            .and_then(Value::as_str)
            .unwrap_or("user")
            .to_string();
        let display_name = account
            .get("displayName")
            .or_else(|| account.get("fullName"))
            .and_then(Value::as_str)
            .unwrap_or(&login)
            .to_string();
        let has_plus = body
            .pointer("/result/plus/hasPlus")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        Ok(AccountInfo {
            uid,
            login,
            display_name,
            has_plus,
        })
    }

    pub fn search_all(&self, query: &str) -> Result<SearchResults, String> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(SearchResults::default());
        }
        let encoded = url::form_urlencoded::byte_serialize(q.as_bytes()).collect::<String>();
        let body = self.get_json(&format!("/search?type=all&text={encoded}&page=0&nocorrect=false"))?;
        let tracks = body
            .pointer("/result/tracks/results")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(parse_track).collect())
            .unwrap_or_default();
        let artists = body
            .pointer("/result/artists/results")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .take(8)
                    .filter_map(|v| {
                        let id = v.get("id").and_then(|x| {
                            x.as_str()
                                .map(str::to_string)
                                .or_else(|| x.as_u64().map(|n| n.to_string()))
                        })?;
                        let name = v.get("name")?.as_str()?.to_string();
                        Some(ArtistItem { id, name })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let albums = body
            .pointer("/result/albums/results")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .take(8)
                    .filter_map(|v| {
                        let id = v.get("id").and_then(|x| {
                            x.as_str()
                                .map(str::to_string)
                                .or_else(|| x.as_u64().map(|n| n.to_string()))
                        })?;
                        let title = v.get("title")?.as_str()?.to_string();
                        let artists = v
                            .get("artists")
                            .and_then(Value::as_array)
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x.get("name").and_then(Value::as_str))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or_default();
                        let year = v.get("year").and_then(Value::as_u64);
                        Some(AlbumItem {
                            id,
                            title,
                            artists,
                            year,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(SearchResults {
            tracks,
            artists,
            albums,
        })
    }

    pub fn artist_tracks(&self, artist_id: &str) -> Result<Vec<TrackItem>, String> {
        let body = self.get_json(&format!("/artists/{artist_id}/tracks?page=0&page-size=50"))?;
        let arr = body
            .pointer("/result/tracks")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(arr.iter().filter_map(parse_track).collect())
    }

    pub fn album_tracks(&self, album_id: &str) -> Result<Vec<TrackItem>, String> {
        let body = self.get_json(&format!("/albums/{album_id}/with-tracks"))?;
        let volumes = body
            .pointer("/result/volumes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut out = Vec::new();
        for vol in volumes {
            if let Some(arr) = vol.as_array() {
                for t in arr {
                    if let Some(item) = parse_track(t) {
                        out.push(item);
                    }
                }
            }
        }
        Ok(out)
    }

    #[allow(dead_code)]
    pub fn search_tracks(&self, query: &str) -> Result<Vec<TrackItem>, String> {
        let q = query.trim();
        if q.is_empty() {
            return Ok(Vec::new());
        }
        let encoded = url::form_urlencoded::byte_serialize(q.as_bytes()).collect::<String>();
        let body = self.get_json(&format!("/search?type=track&text={encoded}&page=0&nocorrect=false"))?;
        let results = body
            .pointer("/result/tracks/results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(results.iter().filter_map(parse_track).collect())
    }

    /// Loads all liked track IDs for the user without fetching full track metadata.
    pub fn liked_track_ids(&self, uid: u64) -> Result<Vec<String>, String> {
        let body = self.get_json(&format!("/users/{uid}/likes/tracks"))?;
        let ids: Vec<String> = body
            .pointer("/result/library/tracks")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        item.get("id").and_then(|v| {
                            v.as_str()
                                .map(str::to_string)
                                .or_else(|| v.as_u64().map(|n| n.to_string()))
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(ids)
    }

    pub fn liked_tracks(&self, uid: u64) -> Result<Vec<TrackItem>, String> {
        let ids = self.liked_track_ids(uid)?;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.fetch_tracks_by_ids(&ids)
    }

    pub fn fetch_tracks_by_ids(&self, ids: &[String]) -> Result<Vec<TrackItem>, String> {
        let url = format!("{API_BASE}/tracks");
        let mut all_tracks = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(200) {
            let resp = self
                .http
                .post(&url)
                .form(&[("track-ids", chunk.join(","))])
                .send()
                .map_err(|e| format!("Ошибка загрузки треков: {e}"))?;
            let status = resp.status();
            let body: Value = resp
                .json()
                .map_err(|e| format!("Ошибка JSON ({status}): {e}"))?;
            if !status.is_success() {
                return Err(format!("HTTP {status} при загрузке треков"));
            }
            if let Some(arr) = body.get("result").and_then(Value::as_array) {
                all_tracks.extend(arr.iter().filter_map(parse_track));
            }
        }
        Ok(all_tracks)
    }

    pub fn user_playlists(&self, uid: u64) -> Result<Vec<PlaylistSummary>, String> {
        let body = self.get_json(&format!("/users/{uid}/playlists/list"))?;
        let arr = body
            .get("result")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(arr
            .iter()
            .filter_map(|item| {
                Some(PlaylistSummary {
                    kind: item.get("kind")?.as_u64()?,
                    title: item.get("title")?.as_str()?.to_string(),
                    track_count: item.get("trackCount").and_then(Value::as_u64).unwrap_or(0),
                })
            })
            .collect())
    }

    pub fn playlist_tracks(&self, uid: u64, kind: u64) -> Result<Vec<TrackItem>, String> {
        let body = self.get_json(&format!("/users/{uid}/playlists/{kind}"))?;
        let tracks = body
            .pointer("/result/tracks")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut out = Vec::with_capacity(tracks.len());
        for entry in &tracks {
            if let Some(t) = entry.get("track").and_then(parse_track) {
                out.push(t);
            }
        }
        Ok(out)
    }

    pub fn set_like(&self, uid: u64, track_id: &str, like: bool) -> Result<(), String> {
        let action = if like { "add-multiple" } else { "remove" };
        let url = format!("{API_BASE}/users/{uid}/likes/tracks/{action}");
        let resp = self
            .http
            .post(&url)
            .form(&[("track-ids", track_id)])
            .send()
            .map_err(|e| format!("Ошибка изменения лайка: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("HTTP {} при изменении лайка", resp.status()));
        }
        Ok(())
    }

    pub fn create_playlist(&self, uid: u64, title: &str) -> Result<PlaylistSummary, String> {
        let url = format!("{API_BASE}/users/{uid}/playlists/create");
        let resp = self
            .http
            .post(&url)
            .form(&[("title", title), ("visibility", "private")])
            .send()
            .map_err(|e| format!("Ошибка создания плейлиста: {e}"))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .map_err(|e| format!("Ошибка JSON ({status}): {e}"))?;
        if !status.is_success() {
            return Err(format!("HTTP {status} при создании плейлиста"));
        }
        let kind = body
            .pointer("/result/kind")
            .and_then(Value::as_u64)
            .ok_or_else(|| "Не получен kind плейлиста".to_string())?;
        Ok(PlaylistSummary {
            kind,
            title: title.to_string(),
            track_count: 0,
        })
    }

    pub fn delete_playlist(&self, uid: u64, kind: u64) -> Result<(), String> {
        let url = format!("{API_BASE}/users/{uid}/playlists/{kind}/delete");
        let resp = self
            .http
            .post(&url)
            .send()
            .map_err(|e| format!("Ошибка удаления плейлиста: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("HTTP {} при удалении плейлиста", resp.status()));
        }
        Ok(())
    }

    pub fn add_track_to_playlist(
        &self,
        uid: u64,
        kind: u64,
        track_id: &str,
        album_id: Option<&str>,
    ) -> Result<(), String> {
        let meta = self.get_json(&format!("/users/{uid}/playlists/{kind}"))?;
        let revision = meta
            .pointer("/result/revision")
            .and_then(Value::as_u64)
            .unwrap_or(1);
        let diff = serde_json::json!([{
            "op": "insert",
            "at": 0,
            "tracks": [{
                "id": track_id,
                "albumId": album_id.unwrap_or(""),
            }]
        }]);
        let url = format!("{API_BASE}/users/{uid}/playlists/{kind}/change-relative");
        let resp = self
            .http
            .post(&url)
            .form(&[
                ("diff", diff.to_string()),
                ("revision", revision.to_string()),
            ])
            .send()
            .map_err(|e| format!("Ошибка добавления в плейлист: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("HTTP {} при добавлении в плейлист", resp.status()));
        }
        Ok(())
    }

    /// Resolves a direct audio stream URL using the standard authenticated `download-info` endpoint
    /// (no DRM circumvention; rejects encrypted/unsupported entries gracefully).
    pub fn resolve_audio_url(&self, track_id: &str) -> Result<String, String> {
        #[derive(Deserialize)]
        struct DownloadInfo {
            codec: String,
            bitrate_in_kbps: Option<u32>,
            #[serde(rename = "bitrateInKbps")]
            bitrate_camel: Option<u32>,
            #[serde(rename = "downloadInfoUrl")]
            download_info_url: String,
        }

        let body = self.get_json(&format!("/tracks/{track_id}/download-info"))?;
        let arr = body
            .get("result")
            .and_then(Value::as_array)
            .ok_or_else(|| "Пустой список download-info".to_string())?;

        let mut candidates: Vec<DownloadInfo> = arr
            .iter()
            .filter_map(|v| serde_json::from_value(v.clone()).ok())
            .filter(|d: &DownloadInfo| {
                matches!(d.codec.as_str(), "mp3" | "aac" | "flac")
            })
            .collect();

        if candidates.is_empty() {
            return Err("Нет неподзащищённого аудиопотока (mp3/aac/flac)".to_string());
        }

        // Prefer highest bitrate MP3 for broadest rodio/symphonia compatibility
        candidates.sort_by_key(|d| {
            let br = d.bitrate_camel.or(d.bitrate_in_kbps).unwrap_or(0);
            let codec_rank = match d.codec.as_str() {
                "mp3" => 2u32,
                "flac" => 1,
                _ => 0,
            };
            (codec_rank, br)
        });
        let best = candidates.pop().unwrap();

        let xml = self
            .http
            .get(&best.download_info_url)
            .send()
            .map_err(|e| format!("Ошибка загрузки метаданных потока: {e}"))?
            .text()
            .map_err(|e| format!("Ошибка чтения XML: {e}"))?;

        build_signed_media_url(&xml)
    }

    pub fn download_audio_bytes(&self, url: &str) -> Result<Vec<u8>, String> {
        let resp = self
            .http
            .get(url)
            .send()
            .map_err(|e| format!("Ошибка загрузки аудио: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("HTTP {} при загрузке аудио", resp.status()));
        }
        let bytes = resp
            .bytes()
            .map_err(|e| format!("Ошибка чтения аудиопотока: {e}"))?;
        Ok(bytes.to_vec())
    }

    /// Loads personalized quick-access Rotor stations for "Моя волна".
    pub fn rotor_dashboard(&self) -> Result<Vec<WaveStation>, String> {
        let body = self.get_json("/rotor/stations/dashboard")?;
        Ok(parse_wave_stations(&body))
    }

    /// Loads the next batch of tracks from "Моя волна" (Rotor station `user:onyourwave`).
    #[allow(dead_code)]
    pub fn wave_tracks(&self, last_track_id: Option<&str>) -> Result<WaveBatch, String> {
        self.wave_tracks_for_station("user:onyourwave", last_track_id)
    }

    /// Loads the next batch of tracks from a specific Rotor station (e.g. `user:onyourwave`, `genre:rock`).
    pub fn wave_tracks_for_station(
        &self,
        station_id: &str,
        last_track_id: Option<&str>,
    ) -> Result<WaveBatch, String> {
        let path = if let Some(tid) = last_track_id {
            format!("/rotor/station/{station_id}/tracks?queue={tid}")
        } else {
            format!("/rotor/station/{station_id}/tracks")
        };
        let body = self.get_json(&path)?;
        let batch_id = body
            .pointer("/result/batchId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let seq = body
            .pointer("/result/sequence")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut seen = std::collections::HashSet::new();
        let mut tracks = Vec::with_capacity(seq.len());
        for entry in &seq {
            if let Some(t) = entry.get("track").and_then(parse_track) {
                if seen.insert(t.id.clone()) {
                    tracks.push(t);
                }
            }
        }
        Ok(WaveBatch { batch_id, tracks })
    }

    /// Reports playback feedback to a Rotor station (`radioStarted`, `trackStarted`, `trackFinished`, `skip`).
    pub fn wave_feedback(
        &self,
        station_id: &str,
        event_type: &str,
        batch_id: &str,
        track: Option<&TrackItem>,
        total_played_sec: f32,
    ) {
        let url = format!("{API_BASE}/rotor/station/{station_id}/feedback?batch-id={batch_id}");
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut payload = serde_json::json!({
            "type": event_type,
            "timestamp": ts,
        });
        if let Some(t) = track {
            let full_id = match &t.album_id {
                Some(aid) if !aid.is_empty() => format!("{}:{aid}", t.id),
                _ => t.id.clone(),
            };
            payload["trackId"] = serde_json::json!(full_id);
            payload["totalPlayedSeconds"] = serde_json::json!(total_played_sec);
        }
        let _ = self.http.post(&url).json(&payload).send();
    }

    /// Updates "Моя волна" tuning (`moodEnergy`, `diversity`, `language`).
    #[allow(dead_code)]
    pub fn set_wave_settings(
        &self,
        mood_energy: &str,
        diversity: &str,
        language: &str,
    ) -> Result<(), String> {
        let url = format!("{API_BASE}/rotor/station/user:onyourwave/settings2");
        let resp = self
            .http
            .post(&url)
            .form(&[
                ("moodEnergy", mood_energy),
                ("diversity", diversity),
                ("language", language),
                ("type", "rotor"),
                ("seed", "user:onyourwave"),
            ])
            .send()
            .map_err(|e| format!("Ошибка настроек волны: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("HTTP {} при обновлении настроек волны", resp.status()));
        }
        Ok(())
    }

    pub fn download_cover_bytes(&self, url: &str) -> Result<Vec<u8>, String> {
        let resp = self
            .http
            .get(url)
            .send()
            .map_err(|e| format!("Ошибка загрузки обложки: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("HTTP {} при загрузке обложки", resp.status()));
        }
        let bytes = resp
            .bytes()
            .map_err(|e| format!("Ошибка чтения обложки: {e}"))?;
        Ok(bytes.to_vec())
    }

    /// Fetches plain text lyrics from Yandex Music `/tracks/{id}/supplement` as a fallback.
    pub fn yandex_plain_lyrics(&self, track_id: &str) -> Option<String> {
        let body = self.get_json(&format!("/tracks/{track_id}/supplement")).ok()?;
        let full = body
            .pointer("/result/lyrics/fullLyrics")
            .and_then(Value::as_str)?;
        let trimmed = full.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}

fn parse_track(v: &Value) -> Option<TrackItem> {
    let id = v.get("id").and_then(|x| {
        x.as_str()
            .map(str::to_string)
            .or_else(|| x.as_u64().map(|n| n.to_string()))
    })?;
    let title = v.get("title")?.as_str()?.to_string();
    let artists = v
        .get("artists")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|a| a.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let first_album = v
        .get("albums")
        .and_then(Value::as_array)
        .and_then(|a| a.first());
    let album = first_album
        .and_then(|a| a.get("title"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let album_id = first_album.and_then(|a| {
        a.get("id").and_then(|x| {
            x.as_str()
                .map(str::to_string)
                .or_else(|| x.as_u64().map(|n| n.to_string()))
        })
    });
    let cover_uri = v
        .get("coverUri")
        .and_then(Value::as_str)
        .or_else(|| first_album.and_then(|a| a.get("coverUri")).and_then(Value::as_str))
        .map(str::to_string);
    let duration_ms = v.get("durationMs").and_then(Value::as_u64).unwrap_or(0);
    let available = v.get("available").and_then(Value::as_bool).unwrap_or(true);

    Some(TrackItem {
        id,
        title,
        artists,
        album,
        album_id,
        cover_uri,
        duration_ms,
        available,
        local_path: None,
    })
}

fn extract_xml_tag<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].trim())
}

pub fn build_signed_media_url(xml: &str) -> Result<String, String> {
    let host = extract_xml_tag(xml, "host").ok_or("XML: отсутствует <host>")?;
    let path = extract_xml_tag(xml, "path").ok_or("XML: отсутствует <path>")?;
    let ts = extract_xml_tag(xml, "ts").ok_or("XML: отсутствует <ts>")?;
    let s = extract_xml_tag(xml, "s").ok_or("XML: отсутствует <s>")?;

    let path_tail = path.strip_prefix('/').unwrap_or(path);
    let mut hasher = Md5::new();
    hasher.update(DOWNLOAD_SALT.as_bytes());
    hasher.update(path_tail.as_bytes());
    hasher.update(s.as_bytes());
    let sign = format!("{:x}", hasher.finalize());

    Ok(format!("https://{host}/get-mp3/{sign}/{ts}{path}"))
}

fn parse_wave_stations(body: &Value) -> Vec<WaveStation> {
    let Some(arr) = body.pointer("/result/stations").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for entry in arr {
        let Some(station) = entry.get("station") else {
            continue;
        };
        let Some(id_type) = station.pointer("/id/type").and_then(Value::as_str) else {
            continue;
        };
        let Some(tag) = station.pointer("/id/tag").and_then(Value::as_str) else {
            continue;
        };
        let Some(name) = station.get("name").and_then(Value::as_str) else {
            continue;
        };
        let key = format!("{id_type}:{tag}");
        if key == "user:onyourwave" || !seen.insert(key) {
            continue;
        }
        let color_hex = station
            .pointer("/icon/backgroundColor")
            .and_then(Value::as_str)
            .map(str::to_string);
        out.push(WaveStation {
            id_type: id_type.to_string(),
            tag: tag.to_string(),
            name: name.to_string(),
            color_hex,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rotor_dashboard_stations() {
        let json = serde_json::json!({
            "result": {
                "stations": [
                    {
                        "station": {
                            "id": { "type": "user", "tag": "onyourwave" },
                            "name": "Моя волна",
                            "icon": { "backgroundColor": "#ffcc00" }
                        }
                    },
                    {
                        "station": {
                            "id": { "type": "genre", "tag": "altrock" },
                            "name": "Альт-поп-рок",
                            "icon": { "backgroundColor": "#D946EF" }
                        }
                    },
                    {
                        "station": {
                            "id": { "type": "genre", "tag": "horrorcore" },
                            "name": "Хорроркор",
                            "icon": { "backgroundColor": "#2DD4BF" }
                        }
                    }
                ]
            }
        });
        let stations = parse_wave_stations(&json);
        assert_eq!(stations.len(), 2);
        assert_eq!(stations[0].station_id(), "genre:altrock");
        assert_eq!(stations[0].name, "Альт-поп-рок");
        assert_eq!(stations[0].color_hex.as_deref(), Some("#D946EF"));
        assert_eq!(stations[1].station_id(), "genre:horrorcore");
    }

    #[test]
    fn parses_xml_and_builds_media_url() {
        let xml = "<download-info><host>s1.example.net</host><path>/a/b</path><ts>123</ts><s>secret</s></download-info>";
        let url = build_signed_media_url(xml).unwrap();
        assert!(url.starts_with("https://s1.example.net/get-mp3/"));
        assert!(url.ends_with("/123/a/b"));
    }

    #[test]
    fn formats_track_duration() {
        let t = TrackItem {
            id: "1".into(),
            title: "Song".into(),
            artists: "Artist".into(),
            album: "Album".into(),
            album_id: Some("10".into()),
            cover_uri: Some("avatars.yandex.net/get-music-content/abc/%%".into()),
            duration_ms: 195_000,
            available: true,
            local_path: None,
        };
        assert_eq!(t.duration_label(), "3:15");
        assert_eq!(
            t.cover_url("200x200").as_deref(),
            Some("https://avatars.yandex.net/get-music-content/abc/200x200")
        );
    }

    #[test]
    fn extracts_token_from_redirect_url_or_raw() {
        let url = "https://music.yandex.ru/#access_token=tok_abc_123&token_type=bearer&expires_in=3600";
        assert_eq!(extract_token_from_input(url), "tok_abc_123");
        assert_eq!(extract_token_from_input("  tok_raw_456  "), "tok_raw_456");
    }
}
