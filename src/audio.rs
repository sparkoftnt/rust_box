//! Simple generated sound and music. Sounds are written as WAV files and
//! played through a system player (paplay, pw-play or aplay) when available.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const RATE: u32 = 16_000;

fn write_wav(path: &Path, samples: &[f32], rate: u32) {
    let mut data = Vec::with_capacity(44 + samples.len() * 2);
    let byte_len = (samples.len() * 2) as u32;
    data.extend_from_slice(b"RIFF");
    data.extend_from_slice(&(36 + byte_len).to_le_bytes());
    data.extend_from_slice(b"WAVEfmt ");
    data.extend_from_slice(&16u32.to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&rate.to_le_bytes());
    data.extend_from_slice(&(rate * 2).to_le_bytes());
    data.extend_from_slice(&2u16.to_le_bytes());
    data.extend_from_slice(&16u16.to_le_bytes());
    data.extend_from_slice(b"data");
    data.extend_from_slice(&byte_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32000.0) as i16;
        data.extend_from_slice(&v.to_le_bytes());
    }
    let _ = fs::write(path, &data);
}

fn env(t: f32, dur: f32, attack: f32) -> f32 {
    if t < attack {
        t / attack.max(0.0001)
    } else {
        let r = (t - attack) / (dur - attack).max(0.0001);
        (1.0 - r).clamp(0.0, 1.0).powf(1.6)
    }
}

fn tone(dur: f32, f0: f32, f1: f32, vol: f32, square: bool, wave: u64) -> Vec<f32> {
    let n = (dur * RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut ph = 0.0f32;
    let mut seed = wave.wrapping_mul(0x9E37_79B9).wrapping_add(1);
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let k = t / dur;
        let f = f0 + (f1 - f0) * k;
        ph += f / RATE as f32 * std::f32::consts::TAU;
        let mut s = ph.sin();
        if square {
            s = (s * 2.2).clamp(-1.0, 1.0) * 0.6;
        }
        if square && f0 < 400.0 {
            // A little edge for horns and drums.
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let nz = (seed & 0xffff) as f32 / 32768.0 - 1.0;
            s = s * 0.8 + nz * 0.12;
        }
        out.push(s * env(t, dur, 0.008) * vol);
    }
    out
}

fn noise(dur: f32, vol: f32, decay: f32, wave: u64) -> Vec<f32> {
    let n = (dur * RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    let mut seed = wave.wrapping_mul(0x85EB_CA6B).wrapping_add(7);
    let mut lp = 0.0f32;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let nz = (seed & 0xffff) as f32 / 32768.0 - 1.0;
        lp += (nz - lp) * 0.25;
        let e = (1.0 - t / dur).clamp(0.0, 1.0).powf(decay);
        out.push(lp * e * vol);
    }
    out
}

fn mix(parts: &[Vec<f32>]) -> Vec<f32> {
    let len = parts.iter().map(|p| p.len()).max().unwrap_or(0);
    let mut out = vec![0.0f32; len];
    for p in parts {
        for (i, &s) in p.iter().enumerate() {
            out[i] += s;
        }
    }
    for s in &mut out {
        *s = s.clamp(-0.95, 0.95);
    }
    out
}

fn delay(samples: &[f32], secs: f32) -> Vec<f32> {
    let zeros = (secs * RATE as f32) as usize;
    let mut out = vec![0.0f32; zeros];
    out.extend_from_slice(samples);
    out
}

fn make_sfx(id: u8) -> Vec<f32> {
    match id {
        0 => mix(&[tone(0.055, 1000.0, 1300.0, 0.30, false, 1)]),
        1 => mix(&[
            tone(0.14, 420.0, 880.0, 0.30, false, 2),
            delay(&tone(0.1, 880.0, 1100.0, 0.15, false, 3), 0.05),
        ]),
        2 => mix(&[
            noise(0.38, 0.65, 2.2, 4),
            tone(0.32, 110.0, 45.0, 0.45, true, 5),
        ]),
        3 => mix(&[
            noise(0.7, 0.55, 1.4, 6),
            delay(&noise(0.4, 0.35, 1.8, 7), 0.12),
            delay(&tone(0.5, 60.0, 38.0, 0.35, true, 8), 0.1),
        ]),
        4 => mix(&[
            tone(0.16, 660.0, 660.0, 0.28, false, 9),
            delay(&tone(0.2, 880.0, 880.0, 0.28, false, 10), 0.10),
        ]),
        5 => mix(&[
            tone(0.5, 220.0, 170.0, 0.38, true, 11),
            delay(&tone(0.45, 294.0, 220.0, 0.25, true, 12), 0.12),
        ]),
        6 => mix(&[
            tone(0.12, 440.0, 440.0, 0.25, false, 13),
            delay(&tone(0.12, 550.0, 550.0, 0.25, false, 14), 0.09),
            delay(&tone(0.22, 660.0, 660.0, 0.28, false, 15), 0.18),
        ]),
        7 => mix(&[
            tone(0.9, 110.0, 104.0, 0.40, false, 16),
            tone(0.8, 220.0, 208.0, 0.18, false, 17),
            tone(0.6, 330.0, 310.0, 0.10, false, 18),
        ]),
        8 => mix(&[
            tone(0.08, 520.0, 520.0, 0.25, false, 19),
            delay(&tone(0.12, 780.0, 780.0, 0.25, false, 20), 0.07),
        ]),
        9 => mix(&[noise(0.45, 0.28, 0.8, 21), tone(0.3, 180.0, 240.0, 0.10, false, 22)]),
        10 => mix(&[
            tone(0.16, 95.0, 70.0, 0.55, true, 23),
            delay(&tone(0.4, 300.0, 250.0, 0.26, true, 24), 0.10),
        ]),
        11 => mix(&[
            tone(0.12, 130.0, 90.0, 0.45, true, 25),
            delay(&tone(0.12, 120.0, 80.0, 0.40, true, 26), 0.14),
        ]),
        12 => mix(&[
            tone(0.16, 780.0, 780.0, 0.26, false, 27),
            delay(&tone(0.25, 1040.0, 1040.0, 0.26, false, 28), 0.10),
        ]),
        _ => tone(0.1, 600.0, 600.0, 0.2, false, 29),
    }
}

fn make_music(secs: f32, variant: u8) -> Vec<f32> {
    let n = (secs * RATE as f32) as usize;
    let mut out = vec![0.0f32; n];
    // Soft chord pads that change every 4 seconds. Track 0 is bright, track 1 is dark.
    let chords: [[f32; 3]; 4] = if variant == 0 {
        [
            [130.81, 196.00, 329.63], // C
            [110.00, 164.81, 261.63], // Am
            [146.83, 220.00, 349.23], // Dm
            [98.00, 146.83, 246.94],  // G
        ]
    } else {
        [
            [98.00, 146.83, 246.94],  // G low
            [87.31, 130.81, 220.00],  // F low
            [110.00, 164.81, 261.63], // Am low
            [82.41, 123.47, 196.00],  // E low
        ]
    };
    // Gentle bell notes on a pentatonic scale.
    let notes = if variant == 0 {
        [523.25, 587.33, 659.25, 783.99, 880.0, 1046.5]
    } else {
        [392.0, 440.0, 523.25, 587.33, 659.25, 783.99]
    };
    let step = if variant == 0 { 1.6 } else { 2.0 };
    let mut note_seed = if variant == 0 {
        0x1234_5678u64
    } else {
        0x9E37_79B9u64
    };
    let mut events: Vec<(f32, f32, usize)> = Vec::new();
    for k in 0..(secs / step) as usize {
        note_seed ^= note_seed << 13;
        note_seed ^= note_seed >> 7;
        note_seed ^= note_seed << 17;
        if note_seed % 5 < 2 {
            continue;
        }
        let t = k as f32 * step + 0.4;
        let idx = (note_seed >> 8) as usize % notes.len();
        events.push((t, 1.4, idx));
    }
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let bar = ((t / 4.0) as usize) % 4;
        let local = t % 4.0;
        let fade = (local / 0.8).min(1.0) * ((4.0 - local) / 0.8).min(1.0);
        let mut s = 0.0f32;
        for (j, &f) in chords[bar].iter().enumerate() {
            let vib = 1.0 + (t * 0.15 + j as f32).sin() * 0.002;
            s += (t * f * vib * std::f32::consts::TAU).sin() * (0.075 - j as f32 * 0.012);
        }
        s *= fade * 0.9 + 0.1;
        for &(et, edur, idx) in &events {
            let dt = t - et;
            if dt >= 0.0 && dt < edur {
                let e = (1.0 - dt / edur).powf(2.0);
                s += (dt * notes[idx] * std::f32::consts::TAU).sin() * e * 0.09;
            }
        }
        // Fade out at the very end to loop cleanly.
        let tail = secs - t;
        if tail < 0.6 {
            s *= tail / 0.6;
        }
        out[i] = s.clamp(-0.8, 0.8);
    }
    out
}

fn find_player() -> Option<&'static str> {
    let cands = ["/usr/bin/paplay", "/usr/bin/pw-play", "/usr/bin/aplay"];
    for c in cands {
        if Path::new(c).exists() {
            return Some(match c {
                "/usr/bin/paplay" => "paplay",
                "/usr/bin/pw-play" => "pw-play",
                _ => "aplay",
            });
        }
    }
    None
}

pub struct Audio {
    dir: Option<PathBuf>,
    player: Option<&'static str>,
    music_child: Option<Child>,
    music_idx: u8,
    enabled: bool,
    volume: u8,
    last_play: Instant,
}

impl Audio {
    pub fn new(enabled: bool, volume: u8) -> Audio {
        let player = find_player();
        let mut dir = None;
        if player.is_some() {
            let d = std::env::temp_dir().join("rust_box_sound");
            if fs::create_dir_all(&d).is_ok() {
                let mut ok = true;
                for id in 0..=12u8 {
                    let p = d.join(format!("sfx_{}.wav", id));
                    if !p.exists() {
                        let samples = make_sfx(id);
                        write_wav(&p, &samples, RATE);
                    }
                    if !p.exists() {
                        ok = false;
                    }
                }
                for (id, name) in [(0u8, "music_a.wav"), (1u8, "music_b.wav")] {
                    let music = d.join(name);
                    if !music.exists() {
                        let samples = make_music(32.0, id);
                        write_wav(&music, &samples, RATE);
                    }
                    if !music.exists() {
                        ok = false;
                    }
                }
                if ok {
                    let _ = fs::File::create(d.join("ok"));
                    dir = Some(d);
                }
            }
        }
        let mut a = Audio {
            dir,
            player,
            music_child: None,
            music_idx: 0,
            enabled: false,
            volume: volume.min(3),
            last_play: Instant::now() - Duration::from_secs(1),
        };
        a.set_enabled(enabled);
        a
    }

    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on && self.dir.is_some() && self.player.is_some();
        if self.enabled {
            self.ensure_music();
        } else if let Some(mut ch) = self.music_child.take() {
            let _ = ch.kill();
        }
    }

    /// Set the volume step: 0 low, 1 medium, 2 high, 3 max. Restarts music.
    pub fn set_volume(&mut self, volume: u8) {
        let v = volume.min(3);
        if v == self.volume {
            return;
        }
        self.volume = v;
        if self.enabled {
            if let Some(mut ch) = self.music_child.take() {
                let _ = ch.kill();
            }
            self.ensure_music();
        }
    }

    fn spawn(&self, path: &Path) -> Option<Child> {
        let player = self.player?;
        let mut cmd = Command::new(player);
        let level = [0.35f32, 0.60, 0.80, 1.0][self.volume.min(3) as usize];
        match player {
            "aplay" => {
                cmd.arg("-q");
            }
            "paplay" => {
                let v = (level * 65536.0) as u32;
                cmd.arg(format!("--volume={}", v.min(65536)));
            }
            "pw-play" => {
                cmd.arg(format!("--volume={:.2}", level));
            }
            _ => {}
        }
        cmd.arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        cmd.spawn().ok()
    }

    fn ensure_music(&mut self) {
        let Some(dir) = self.dir.clone() else {
            return;
        };
        let need = match &mut self.music_child {
            Some(ch) => matches!(ch.try_wait(), Ok(Some(_)) | Err(_)),
            None => true,
        };
        if need {
            let idx = self.music_idx;
            self.music_idx = 1 - self.music_idx;
            let path = dir.join(if idx == 0 { "music_a.wav" } else { "music_b.wav" });
            self.music_child = self.spawn(&path);
        }
    }

    pub fn update(&mut self) {
        if self.enabled {
            self.ensure_music();
        }
    }

    pub fn play(&mut self, id: u8) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        if now.duration_since(self.last_play) < Duration::from_millis(30) {
            return;
        }
        self.last_play = now;
        let Some(dir) = self.dir.clone() else {
            return;
        };
        let path = dir.join(format!("sfx_{}.wav", id.min(12)));
        let _ = self.spawn(&path);
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        if let Some(mut ch) = self.music_child.take() {
            let _ = ch.kill();
        }
    }
}

