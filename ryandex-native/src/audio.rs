use rodio::cpal::traits::{DeviceTrait, HostTrait};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::f32::consts::PI;
use std::io::Cursor;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const EQ_FREQS: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

pub const EQ_LABELS: [&str; 10] = [
    "32", "64", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];

pub const EQ_PRESETS: [(&str, [f32; 10]); 6] = [
    ("Flat", [0.0; 10]),
    ("Bass", [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.5]),
    ("Rock", [4.0, 3.0, 1.0, -1.0, -1.5, 0.5, 2.5, 3.5, 3.0, 2.5]),
    ("Electronic", [5.0, 4.0, 2.0, 0.0, -2.0, 0.0, 2.0, 3.5, 4.5, 4.0]),
    ("Vocal", [-2.0, -1.5, -0.5, 1.5, 3.5, 4.0, 3.0, 1.0, 0.0, -1.0]),
    ("Acoustic", [3.0, 2.5, 1.0, 0.5, 1.0, 1.0, 2.0, 2.5, 2.0, 1.5]),
];

#[derive(Debug, Clone, Default)]
pub struct AudioSnapshot {
    pub is_playing: bool,
    pub is_paused: bool,
    pub finished: bool,
    pub error: Option<String>,
}

pub enum AudioCommand {
    PlayBytes(Vec<u8>),
    TogglePause,
    Stop,
    SetVolume(f32),
    Seek(Duration),
    SetEq { enabled: bool, bands: [f32; 10] },
    SetNormalize(bool),
    SetDevice(Option<String>),
}

/// Lists available Windows audio output device names.
pub fn list_output_devices() -> Vec<String> {
    let host = rodio::cpal::default_host();
    let Ok(devices) = host.output_devices() else {
        return Vec::new();
    };
    devices
        .filter_map(|d| d.name().ok())
        .collect()
}

fn open_output_stream(
    preferred: Option<&str>,
) -> Option<(OutputStream, rodio::OutputStreamHandle)> {
    if let Some(name) = preferred {
        let host = rodio::cpal::default_host();
        if let Ok(mut devices) = host.output_devices() {
            if let Some(dev) = devices.find(|d| d.name().ok().as_deref() == Some(name)) {
                if let Ok(pair) = OutputStream::try_from_device(&dev) {
                    return Some(pair);
                }
            }
        }
    }
    OutputStream::try_default().ok()
}

#[derive(Clone, Copy)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl BiquadCoeffs {
    fn peaking(sample_rate: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.48 {
            return Self {
                b0: 1.0,
                b1: 0.0,
                b2: 0.0,
                a1: 0.0,
                a2: 0.0,
            };
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadState {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadState {
    #[inline]
    fn process(&mut self, c: &BiquadCoeffs, x: f32) -> f32 {
        let y = c.b0 * x + c.b1 * self.x1 + c.b2 * self.x2 - c.a1 * self.y1 - c.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

#[derive(Clone)]
struct EqParams {
    enabled: bool,
    normalize: bool,
    bands: [f32; 10],
    version: u64,
}

struct EqSource<S: Source<Item = f32>> {
    inner: S,
    params: Arc<Mutex<EqParams>>,
    last_version: u64,
    enabled: bool,
    normalize: bool,
    coeffs: [BiquadCoeffs; 10],
    states: [[BiquadState; 10]; 8],
    channel_idx: usize,
    channels: usize,
    sample_rate: f32,
}

impl<S: Source<Item = f32>> EqSource<S> {
    fn new(inner: S, params: Arc<Mutex<EqParams>>) -> Self {
        let channels = (inner.channels() as usize).clamp(1, 8);
        let sample_rate = inner.sample_rate().max(8000) as f32;
        let (enabled, normalize, bands, version) = params
            .lock()
            .map(|p| (p.enabled, p.normalize, p.bands, p.version))
            .unwrap_or((false, false, [0.0; 10], 0));
        let coeffs = build_coeffs(sample_rate, &bands);
        Self {
            inner,
            params,
            last_version: version,
            enabled,
            normalize,
            coeffs,
            states: [[BiquadState::default(); 10]; 8],
            channel_idx: 0,
            channels,
            sample_rate,
        }
    }

    fn refresh_params(&mut self) {
        if let Ok(p) = self.params.try_lock() {
            if p.version != self.last_version {
                self.last_version = p.version;
                self.enabled = p.enabled;
                self.normalize = p.normalize;
                self.coeffs = build_coeffs(self.sample_rate, &p.bands);
            }
        }
    }
}

fn build_coeffs(sample_rate: f32, bands: &[f32; 10]) -> [BiquadCoeffs; 10] {
    let mut out = [BiquadCoeffs {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    }; 10];
    for i in 0..10 {
        out[i] = BiquadCoeffs::peaking(sample_rate, EQ_FREQS[i], 1.414, bands[i]);
    }
    out
}

impl<S: Source<Item = f32>> Iterator for EqSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let mut sample = self.inner.next()?;
        if self.channel_idx == 0 {
            self.refresh_params();
        }
        let ch = self.channel_idx;
        self.channel_idx = (self.channel_idx + 1) % self.channels;
        if self.enabled {
            for b in 0..10 {
                sample = self.states[ch][b].process(&self.coeffs[b], sample);
            }
        }
        if self.normalize {
            // Soft loudness lift + tanh limiter to prevent harsh clipping
            sample = (sample * 1.18).tanh();
        } else {
            sample = sample.clamp(-1.0, 1.0);
        }
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for EqSource<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }
    fn channels(&self) -> u16 {
        self.inner.channels()
    }
    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        self.states = [[BiquadState::default(); 10]; 8];
        self.inner.try_seek(pos)
    }
}

pub struct AudioEngine {
    tx: Sender<AudioCommand>,
    snapshot: Arc<Mutex<AudioSnapshot>>,
}

/// Converts a UI slider position `[0.0, 1.0]` into a perceptually smooth linear gain.
pub fn ui_volume_to_gain(ui_vol: f32) -> f32 {
    let v = ui_vol.clamp(0.0, 1.0);
    if v <= 0.001 {
        0.0
    } else {
        v.powf(2.5)
    }
}

impl AudioEngine {
    pub fn spawn(
        initial_volume: f32,
        eq_enabled: bool,
        eq_bands: [f32; 10],
        normalize: bool,
        preferred_device: Option<String>,
    ) -> Self {
        let (tx, rx): (Sender<AudioCommand>, Receiver<AudioCommand>) = mpsc::channel();
        let snapshot = Arc::new(Mutex::new(AudioSnapshot::default()));
        let snap_bg = Arc::clone(&snapshot);
        let eq_params = Arc::new(Mutex::new(EqParams {
            enabled: eq_enabled,
            normalize,
            bands: eq_bands,
            version: 1,
        }));

        thread::spawn(move || {
            let Some((mut _stream, mut handle)) = open_output_stream(preferred_device.as_deref())
            else {
                if let Ok(mut s) = snap_bg.lock() {
                    s.error = Some("Не найдено аудиоустройство вывода".to_string());
                }
                return;
            };

            let mut gain = ui_volume_to_gain(initial_volume);
            let mut sink: Option<Sink> = None;

            loop {
                match rx.recv_timeout(Duration::from_millis(120)) {
                    Ok(cmd) => match cmd {
                        AudioCommand::PlayBytes(bytes) => {
                            if let Some(old) = sink.take() {
                                old.stop();
                            }
                            match Decoder::new(Cursor::new(bytes)) {
                                Ok(source) => match Sink::try_new(&handle) {
                                    Ok(new_sink) => {
                                        let eq_src =
                                            EqSource::new(source.convert_samples::<f32>(), Arc::clone(&eq_params));
                                        new_sink.set_volume(gain);
                                        new_sink.append(eq_src);
                                        sink = Some(new_sink);
                                        if let Ok(mut s) = snap_bg.lock() {
                                            s.is_playing = true;
                                            s.is_paused = false;
                                            s.finished = false;
                                            s.error = None;
                                        }
                                    }
                                    Err(e) => {
                                        if let Ok(mut s) = snap_bg.lock() {
                                            s.error = Some(format!("Ошибка аудиовыхода: {e}"));
                                            s.is_playing = false;
                                        }
                                    }
                                },
                                Err(e) => {
                                    if let Ok(mut s) = snap_bg.lock() {
                                        s.error = Some(format!("Ошибка декодирования аудио: {e}"));
                                        s.is_playing = false;
                                    }
                                }
                            }
                        }
                        AudioCommand::TogglePause => {
                            if let Some(ref cur) = sink {
                                if cur.is_paused() {
                                    cur.play();
                                    if let Ok(mut s) = snap_bg.lock() {
                                        s.is_paused = false;
                                    }
                                } else {
                                    cur.pause();
                                    if let Ok(mut s) = snap_bg.lock() {
                                        s.is_paused = true;
                                    }
                                }
                            }
                        }
                        AudioCommand::Stop => {
                            if let Some(old) = sink.take() {
                                old.stop();
                            }
                            if let Ok(mut s) = snap_bg.lock() {
                                s.is_playing = false;
                                s.is_paused = false;
                                s.finished = false;
                            }
                        }
                        AudioCommand::SetVolume(v) => {
                            gain = ui_volume_to_gain(v);
                            if let Some(ref cur) = sink {
                                cur.set_volume(gain);
                            }
                        }
                        AudioCommand::Seek(pos) => {
                            if let Some(ref cur) = sink {
                                let _ = cur.try_seek(pos);
                            }
                        }
                        AudioCommand::SetEq { enabled, bands } => {
                            if let Ok(mut p) = eq_params.lock() {
                                p.enabled = enabled;
                                p.bands = bands;
                                p.version = p.version.wrapping_add(1);
                            }
                        }
                        AudioCommand::SetNormalize(norm) => {
                            if let Ok(mut p) = eq_params.lock() {
                                p.normalize = norm;
                                p.version = p.version.wrapping_add(1);
                            }
                        }
                        AudioCommand::SetDevice(dev) => {
                            if let Some((new_stream, new_handle)) =
                                open_output_stream(dev.as_deref())
                            {
                                _stream = new_stream;
                                handle = new_handle;
                                if let Some(old) = sink.take() {
                                    old.stop();
                                }
                                if let Ok(mut s) = snap_bg.lock() {
                                    s.is_playing = false;
                                    s.is_paused = false;
                                }
                            }
                        }
                    },
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if let Some(ref cur) = sink {
                            if cur.empty() {
                                sink = None;
                                if let Ok(mut s) = snap_bg.lock() {
                                    if s.is_playing {
                                        s.is_playing = false;
                                        s.is_paused = false;
                                        s.finished = true;
                                    }
                                }
                            }
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        Self { tx, snapshot }
    }

    pub fn play_bytes(&self, bytes: Vec<u8>) {
        let _ = self.tx.send(AudioCommand::PlayBytes(bytes));
    }

    pub fn toggle_pause(&self) {
        let _ = self.tx.send(AudioCommand::TogglePause);
    }

    pub fn stop(&self) {
        let _ = self.tx.send(AudioCommand::Stop);
    }

    pub fn set_volume(&self, volume: f32) {
        let _ = self.tx.send(AudioCommand::SetVolume(volume));
    }

    pub fn seek(&self, pos: Duration) {
        let _ = self.tx.send(AudioCommand::Seek(pos));
    }

    pub fn set_eq(&self, enabled: bool, bands: [f32; 10]) {
        let _ = self.tx.send(AudioCommand::SetEq { enabled, bands });
    }

    pub fn set_normalize(&self, normalize: bool) {
        let _ = self.tx.send(AudioCommand::SetNormalize(normalize));
    }

    pub fn set_device(&self, device: Option<String>) {
        let _ = self.tx.send(AudioCommand::SetDevice(device));
    }

    pub fn snapshot(&self) -> AudioSnapshot {
        self.snapshot
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn clear_finished(&self) {
        if let Ok(mut s) = self.snapshot.lock() {
            s.finished = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_curve_is_perceptual_and_monotonic() {
        assert_eq!(ui_volume_to_gain(0.0), 0.0);
        assert!((ui_volume_to_gain(1.0) - 1.0).abs() < 1e-6);
        let g25 = ui_volume_to_gain(0.25);
        let g50 = ui_volume_to_gain(0.50);
        let g75 = ui_volume_to_gain(0.75);
        assert!(g25 < g50 && g50 < g75 && g75 < 1.0);
        assert!(g50 < 0.25);
        assert!(g25 < 0.05);
    }

    #[test]
    fn biquad_passthrough_when_zero_gain() {
        let c = BiquadCoeffs::peaking(44100.0, 1000.0, 1.414, 0.0);
        let mut s = BiquadState::default();
        assert!((s.process(&c, 0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn biquad_boosts_positive_gain() {
        let c = BiquadCoeffs::peaking(44100.0, 1000.0, 1.414, 6.0);
        let mut s = BiquadState::default();
        let out = s.process(&c, 0.5);
        assert!(out > 0.5);
    }
}
