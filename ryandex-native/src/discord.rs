#[cfg(windows)]
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
type IpcStream = std::fs::File;
#[cfg(unix)]
type IpcStream = std::os::unix::net::UnixStream;

// Public Discord Application ID (replace with your own if you want custom assets)
const DISCORD_CLIENT_ID: &str = "1163549400073355295";

#[derive(Debug, Clone)]
pub enum DiscordCommand {
    Update {
        title: String,
        artist: String,
        cover_url: Option<String>,
        duration_sec: u64,
        elapsed_sec: u64,
        is_playing: bool,
    },
    Clear,
}

/// Lightweight zero-dependency Discord Rich Presence client.
/// Uses Named Pipes on Windows and Unix Domain Sockets on Linux/macOS.
/// Fails silently when Discord is not running.
pub struct DiscordRpc {
    tx: Sender<DiscordCommand>,
}

impl DiscordRpc {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<DiscordCommand>();
        thread::spawn(move || {
            let mut pipe: Option<IpcStream> = None;
            while let Ok(cmd) = rx.recv() {
                if pipe.is_none() {
                    pipe = connect_discord_pipe();
                    if let Some(ref mut f) = pipe {
                        let hs = serde_json::json!({
                            "v": 1,
                            "client_id": DISCORD_CLIENT_ID,
                        });
                        if send_frame(f, 0, &hs.to_string()).is_err() {
                            pipe = None;
                            continue;
                        }
                        // Drain handshake response (non-fatal)
                        let mut hdr = [0u8; 8];
                        if f.read_exact(&mut hdr).is_ok() {
                            let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
                            if len > 0 && len < 65_536 {
                                let mut buf = vec![0u8; len];
                                let _ = f.read_exact(&mut buf);
                            }
                        }
                    }
                }
                let Some(ref mut f) = pipe else {
                    continue;
                };

                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let pid = std::process::id();

                let payload = match cmd {
                    DiscordCommand::Update {
                        title,
                        artist,
                        cover_url,
                        duration_sec,
                        elapsed_sec,
                        is_playing,
                    } => {
                        let mut activity = serde_json::json!({
                            "type": 2, // Listening
                            "details": truncate(&title, 120),
                            "state": truncate(&artist, 120),
                        });
                        if is_playing && duration_sec > 0 {
                            let start = now.saturating_sub(elapsed_sec);
                            let end = start + duration_sec;
                            activity["timestamps"] = serde_json::json!({
                                "start": start,
                                "end": end,
                            });
                        }
                        if let Some(url) = cover_url {
                            activity["assets"] = serde_json::json!({
                                "large_image": url,
                                "large_text": "RYandexMusic",
                            });
                        }
                        serde_json::json!({
                            "cmd": "SET_ACTIVITY",
                            "args": {
                                "pid": pid,
                                "activity": activity,
                            },
                            "nonce": format!("{now}"),
                        })
                    }
                    DiscordCommand::Clear => serde_json::json!({
                        "cmd": "SET_ACTIVITY",
                        "args": { "pid": pid },
                        "nonce": format!("{now}"),
                    }),
                };

                if send_frame(f, 1, &payload.to_string()).is_err() {
                    pipe = None;
                }
            }
        });
        Self { tx }
    }

    pub fn update(
        &self,
        title: String,
        artist: String,
        cover_url: Option<String>,
        duration_sec: u64,
        elapsed_sec: u64,
        is_playing: bool,
    ) {
        let _ = self.tx.send(DiscordCommand::Update {
            title,
            artist,
            cover_url,
            duration_sec,
            elapsed_sec,
            is_playing,
        });
    }

    pub fn clear(&self) {
        let _ = self.tx.send(DiscordCommand::Clear);
    }
}

#[cfg(windows)]
fn connect_discord_pipe() -> Option<IpcStream> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        if let Ok(f) = OpenOptions::new().read(true).write(true).open(&path) {
            return Some(f);
        }
    }
    None
}

#[cfg(unix)]
fn connect_discord_pipe() -> Option<IpcStream> {
    let mut dirs = Vec::new();
    for var in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
        if let Ok(val) = std::env::var(var) {
            if !val.is_empty() {
                dirs.push(val);
            }
        }
    }
    dirs.push("/tmp".to_string());

    for base in &dirs {
        for sub in [
            "",
            "/app/com.discordapp.Discord",
            "/snap.discord",
            "/discord-ptb",
            "/discord-canary",
        ] {
            for i in 0..10 {
                let path = format!("{base}{sub}/discord-ipc-{i}");
                if let Ok(stream) = std::os::unix::net::UnixStream::connect(&path) {
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
                    return Some(stream);
                }
            }
        }
    }
    None
}

fn send_frame(file: &mut IpcStream, opcode: u32, json: &str) -> std::io::Result<()> {
    let bytes = json.as_bytes();
    let mut header = [0u8; 8];
    header[0..4].copy_from_slice(&opcode.to_le_bytes());
    header[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    file.write_all(&header)?;
    file.write_all(bytes)?;
    file.flush()
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        s.chars().take(max_chars).collect()
    }
}
