use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
};
use std::ffi::c_void;
use std::sync::mpsc::Sender;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum SmtcAction {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    SetPosition(Duration),
}

/// Bridge to Windows SystemMediaTransportControls (SMTC / GSMTC).
/// Publishes track title, artist, album, cover art URL, duration, playback state and position
/// to the Windows media overlay, lock screen, Wallpaper Engine, Lively Wallpaper, Rainmeter,
/// WebNowPlaying, and taskbar music widgets.
pub struct SmtcController {
    controls: MediaControls,
}

impl SmtcController {
    pub fn new(hwnd: isize, tx: Sender<SmtcAction>) -> Option<Self> {
        let config = PlatformConfig {
            dbus_name: "ryandex_music",
            display_name: "RYandexMusic",
            hwnd: if hwnd != 0 {
                Some(hwnd as *mut c_void)
            } else {
                None
            },
        };

        let mut controls = MediaControls::new(config).ok()?;
        let _ = controls.attach(move |event: MediaControlEvent| {
            let action = match event {
                MediaControlEvent::Play => Some(SmtcAction::Play),
                MediaControlEvent::Pause => Some(SmtcAction::Pause),
                MediaControlEvent::Toggle => Some(SmtcAction::Toggle),
                MediaControlEvent::Next => Some(SmtcAction::Next),
                MediaControlEvent::Previous => Some(SmtcAction::Previous),
                MediaControlEvent::Stop => Some(SmtcAction::Stop),
                MediaControlEvent::SetPosition(MediaPosition(pos)) => {
                    Some(SmtcAction::SetPosition(pos))
                }
                _ => None,
            };
            if let Some(a) = action {
                let _ = tx.send(a);
            }
        });

        Some(Self { controls })
    }

    pub fn set_metadata(
        &mut self,
        title: &str,
        artist: &str,
        album: Option<&str>,
        cover_url: Option<&str>,
        duration: Duration,
    ) {
        let _ = self.controls.set_metadata(MediaMetadata {
            title: Some(title),
            artist: Some(artist),
            album,
            cover_url,
            duration: (duration.as_millis() > 0).then_some(duration),
        });
    }

    pub fn set_playback(&mut self, is_playing: bool, is_paused: bool, position: Duration) {
        let progress = Some(MediaPosition(position));
        let state = if !is_playing {
            MediaPlayback::Stopped
        } else if is_paused {
            MediaPlayback::Paused { progress }
        } else {
            MediaPlayback::Playing { progress }
        };
        let _ = self.controls.set_playback(state);
    }
}
