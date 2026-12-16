//! Pure-Rust in-memory WAV synthesizer + native Windows async PlaySoundW playback.
//! Zero external audio assets, zero bloat, 100% offline.

use std::f32::consts::PI;

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertSound {
    AppleChime,
    LoudHorn,
    ZenBell,
    LevelUp,
    SubtlePing,
}

impl AlertSound {
    pub const ALL: [AlertSound; 5] = [
        AlertSound::AppleChime,
        AlertSound::LoudHorn,
        AlertSound::ZenBell,
        AlertSound::LevelUp,
        AlertSound::SubtlePing,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (AlertSound::AppleChime, Lang::Pt) => "Apple Cristal (Padrão)",
            (AlertSound::AppleChime, Lang::En) => "Apple Chime (Default)",
            (AlertSound::AppleChime, Lang::Es) => "Apple Cristal (Defecto)",
            (AlertSound::LoudHorn, Lang::Pt) => "Buzina Alta",
            (AlertSound::LoudHorn, Lang::En) => "Loud Air Horn",
            (AlertSound::LoudHorn, Lang::Es) => "Bocina Alta",
            (AlertSound::ZenBell, Lang::Pt) => "Sino Zen",
            (AlertSound::ZenBell, Lang::En) => "Zen Bell",
            (AlertSound::ZenBell, Lang::Es) => "Campana Zen",
            (AlertSound::LevelUp, _) => "Level Up",
            (AlertSound::SubtlePing, Lang::Pt) => "Ping Sutil",
            (AlertSound::SubtlePing, Lang::En) => "Subtle Ping",
            (AlertSound::SubtlePing, Lang::Es) => "Ping Sutil",
        }
    }
}

const SAMPLE_RATE: u32 = 44_100;

/// Synthesize a complete 16-bit mono PCM WAV buffer for the given sound preset.
pub fn synthesize_wav(sound: AlertSound) -> Vec<u8> {
    let samples: Vec<i16> = match sound {
        AlertSound::AppleChime => synth_apple_chime(),
        AlertSound::LoudHorn => synth_loud_horn(),
        AlertSound::ZenBell => synth_zen_bell(),
        AlertSound::LevelUp => synth_level_up(),
        AlertSound::SubtlePing => synth_subtle_ping(),
    };
    encode_wav_pcm16(&samples, SAMPLE_RATE)
}

/// Apple-inspired glassy 3-note crystal chime (F5 -> A5 -> C6 with warm bell overtones).
fn synth_apple_chime() -> Vec<i16> {
    let total_secs = 0.95;
    let len = (SAMPLE_RATE as f32 * total_secs) as usize;
    let mut mix = vec![0.0f32; len];

    let notes = [
        (0.00_f32, 698.46_f32, 0.55_f32, 0.42_f32), // F5
        (0.11_f32, 880.00_f32, 0.55_f32, 0.44_f32), // A5
        (0.22_f32, 1046.50_f32, 0.72_f32, 0.48_f32), // C6
    ];

    for (start, freq, dur, amp) in notes {
        let s0 = (start * SAMPLE_RATE as f32) as usize;
        let n = (dur * SAMPLE_RATE as f32) as usize;
        for i in 0..n {
            let idx = s0 + i;
            if idx >= len {
                break;
            }
            let t = i as f32 / SAMPLE_RATE as f32;
            let attack = (t / 0.006).min(1.0);
            let decay = (-t * 6.5).exp();
            let env = attack * decay;
            let sig = (2.0 * PI * freq * t).sin()
                + 0.30 * (2.0 * PI * freq * 2.0 * t).sin() * (-t * 10.0).exp()
                + 0.12 * (2.0 * PI * freq * 3.0 * t).sin() * (-t * 14.0).exp();
            mix[idx] += sig * env * amp;
        }
    }
    to_i16(&mix)
}

/// Unmistakable LOUD dual-tone stadium air horn (double punchy blast with rich harmonics).
fn synth_loud_horn() -> Vec<i16> {
    let total_secs = 1.05;
    let len = (SAMPLE_RATE as f32 * total_secs) as usize;
    let mut mix = vec![0.0f32; len];

    // Two energetic blasts: short-punch + strong-hold
    let blasts = [(0.00_f32, 0.22_f32), (0.28_f32, 0.72_f32)];
    for (start, dur) in blasts {
        let s0 = (start * SAMPLE_RATE as f32) as usize;
        let n = (dur * SAMPLE_RATE as f32) as usize;
        for i in 0..n {
            let idx = s0 + i;
            if idx >= len {
                break;
            }
            let t = i as f32 / SAMPLE_RATE as f32;
            let attack = (t / 0.012).min(1.0);
            let release = ((dur - t) / 0.045).clamp(0.0, 1.0);
            let env = attack * release;

            // Classic dual air-horn detuned frequencies (392 Hz + 493.88 Hz) with brassy harmonics
            let f1 = 392.0 + 4.0 * (2.0 * PI * 6.0 * t).sin();
            let f2 = 493.88 + 4.0 * (2.0 * PI * 6.0 * t).sin();
            let mut sig = 0.0f32;
            for h in 1..=5 {
                let hf = h as f32;
                let w = 1.0 / (hf * 0.85);
                sig += w * (2.0 * PI * f1 * hf * t).sin();
                sig += w * (2.0 * PI * f2 * hf * t).sin();
            }
            // Soft-clip saturation for loud, full air-horn punch
            let driven = (sig * 0.65).tanh();
            mix[idx] += driven * env * 0.95;
        }
    }
    to_i16(&mix)
}

/// Warm macOS Glass / Zen resonant bell.
fn synth_zen_bell() -> Vec<i16> {
    let total_secs = 1.15;
    let len = (SAMPLE_RATE as f32 * total_secs) as usize;
    let mut mix = vec![0.0f32; len];
    let base = 523.25_f32; // C5
    for (i, sample) in mix.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.008).min(1.0);
        let sig = (2.0 * PI * base * t).sin() * (-t * 3.2).exp()
            + 0.45 * (2.0 * PI * base * 2.003 * t).sin() * (-t * 5.0).exp()
            + 0.20 * (2.0 * PI * base * 3.01 * t).sin() * (-t * 7.5).exp();
        *sample = sig * attack * 0.55;
    }
    to_i16(&mix)
}

/// Crisp 4-note ascending XP Level-Up arpeggio (C5 -> E5 -> G5 -> C6).
fn synth_level_up() -> Vec<i16> {
    let total_secs = 0.68;
    let len = (SAMPLE_RATE as f32 * total_secs) as usize;
    let mut mix = vec![0.0f32; len];
    let notes = [
        (0.00_f32, 523.25_f32, 0.14_f32),
        (0.10_f32, 659.25_f32, 0.14_f32),
        (0.20_f32, 783.99_f32, 0.14_f32),
        (0.30_f32, 1046.50_f32, 0.36_f32),
    ];
    for (start, freq, dur) in notes {
        let s0 = (start * SAMPLE_RATE as f32) as usize;
        let n = (dur * SAMPLE_RATE as f32) as usize;
        for i in 0..n {
            let idx = s0 + i;
            if idx >= len {
                break;
            }
            let t = i as f32 / SAMPLE_RATE as f32;
            let attack = (t / 0.005).min(1.0);
            let decay = (-t * 7.0).exp();
            let sig = (2.0 * PI * freq * t).sin() + 0.25 * (2.0 * PI * freq * 2.0 * t).sin();
            mix[idx] += sig * attack * decay * 0.50;
        }
    }
    to_i16(&mix)
}

/// Minimalist single Apple Ping (C6).
fn synth_subtle_ping() -> Vec<i16> {
    let total_secs = 0.48;
    let len = (SAMPLE_RATE as f32 * total_secs) as usize;
    let mut mix = vec![0.0f32; len];
    let freq = 1046.50_f32;
    for (i, sample) in mix.iter_mut().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.004).min(1.0);
        let decay = (-t * 8.5).exp();
        let sig = (2.0 * PI * freq * t).sin() + 0.18 * (2.0 * PI * freq * 2.0 * t).sin();
        *sample = sig * attack * decay * 0.52;
    }
    to_i16(&mix)
}

fn to_i16(mix: &[f32]) -> Vec<i16> {
    mix.iter()
        .map(|&v| (v.clamp(-0.98, 0.98) * 32767.0) as i16)
        .collect()
}

fn encode_wav_pcm16(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    buf.extend_from_slice(&1u16.to_le_bytes());  // AudioFormat = PCM
    buf.extend_from_slice(&1u16.to_le_bytes());  // Channels = 1 (mono)
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // ByteRate
    buf.extend_from_slice(&2u16.to_le_bytes());  // BlockAlign
    buf.extend_from_slice(&16u16.to_le_bytes()); // BitsPerSample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    buf
}

/// Play the selected notification sound asynchronously on a tiny detached thread
/// so the audio buffer stays alive for the full duration without blocking the UI.
#[cfg(target_os = "windows")]
pub fn play_alert_sound(sound: AlertSound) {
    use windows::core::PCWSTR;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};

    std::thread::spawn(move || {
        let wav = synthesize_wav(sound);
        unsafe {
            let _ = PlaySoundW(
                PCWSTR(wav.as_ptr() as *const u16),
                None,
                SND_MEMORY | SND_SYNC | SND_NODEFAULT,
            );
        }
    });
}

#[cfg(not(target_os = "windows"))]
pub fn play_alert_sound(_sound: AlertSound) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_alert_sounds_produce_valid_wav() {
        for s in AlertSound::ALL {
            let wav = synthesize_wav(s);
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
        }
    }
}
