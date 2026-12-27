use std::sync::mpsc::Sender;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKeyEvent {
    PlayPause,
    Next,
    Previous,
    Stop,
}

/// Spawns a tiny background thread registering Windows global media hotkeys
/// (works even when the player is minimized or hidden in the system tray).
#[cfg(windows)]
pub fn spawn_media_key_listener(tx: Sender<MediaKeyEvent>) {
    use std::thread;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE,
        VK_MEDIA_PREV_TRACK, VK_MEDIA_STOP,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    const ID_PLAY_PAUSE: i32 = 1;
    const ID_NEXT: i32 = 2;
    const ID_PREV: i32 = 3;
    const ID_STOP: i32 = 4;

    thread::spawn(move || unsafe {
        let _ = RegisterHotKey(std::ptr::null_mut(), ID_PLAY_PAUSE, 0, VK_MEDIA_PLAY_PAUSE as u32);
        let _ = RegisterHotKey(std::ptr::null_mut(), ID_NEXT, 0, VK_MEDIA_NEXT_TRACK as u32);
        let _ = RegisterHotKey(std::ptr::null_mut(), ID_PREV, 0, VK_MEDIA_PREV_TRACK as u32);
        let _ = RegisterHotKey(std::ptr::null_mut(), ID_STOP, 0, VK_MEDIA_STOP as u32);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY {
                let ev = match msg.wParam as i32 {
                    ID_PLAY_PAUSE => Some(MediaKeyEvent::PlayPause),
                    ID_NEXT => Some(MediaKeyEvent::Next),
                    ID_PREV => Some(MediaKeyEvent::Previous),
                    ID_STOP => Some(MediaKeyEvent::Stop),
                    _ => None,
                };
                if let Some(e) = ev {
                    if tx.send(e).is_err() {
                        break;
                    }
                }
            }
        }

        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_PLAY_PAUSE);
        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_NEXT);
        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_PREV);
        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_STOP);
    });
}

/// On Linux, global media keys are handled via MPRIS2 (D-Bus) in `smtc.rs`.
#[cfg(not(windows))]
pub fn spawn_media_key_listener(_tx: Sender<MediaKeyEvent>) {}
