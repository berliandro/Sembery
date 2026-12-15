//! Procedural UI notification sounds (no audio assets).
//!
//! Sounds are synthesized in memory as tiny 16-bit mono WAV buffers and played
//! asynchronously on Windows via winmm's PlaySound. Disabled by default in
//! Preferences; non-Windows builds are a silent no-op.

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Success,
    Notify,
    Error,
}

fn sample_rate() -> u32 {
    22050
}

/// Synthesizes a short, soft notification tone as a RIFF/WAVE buffer.
pub fn synthesize(kind: Sound) -> Vec<u8> {
    let rate = sample_rate();
    let (duration_ms, notes): (u32, &[(f32, f32, f32)]) = match kind {
        Sound::Success => (150, &[(523.25, 0.0, 0.65), (783.99, 0.65, 0.35)]),
        Sound::Notify => (85, &[(659.25, 0.0, 1.0)]),
        Sound::Error => (150, &[(220.0, 0.0, 0.6), (185.0, 0.6, 0.4)]),
    };
    let sample_count = (rate as f32 * duration_ms as f32 / 1000.0) as usize;
    let mut pcm: Vec<i16> = Vec::with_capacity(sample_count);
    for index in 0..sample_count {
        let t = index as f32 / rate as f32;
        let progress = index as f32 / sample_count as f32;
        let mut value = 0.0f32;
        for &(frequency, start_fraction, weight) in notes {
            let start = start_fraction * duration_ms as f32 / 1000.0;
            if t >= start {
                let local = t - start;
                let attack = (local / 0.006).clamp(0.0, 1.0);
                let decay = (-local * 24.0).exp();
                value += weight
                    * attack
                    * decay
                    * (2.0 * std::f32::consts::PI * frequency * local).sin();
            }
        }
        let fade = (1.0 - progress).clamp(0.0, 1.0).sqrt();
        let mixed = (value * fade * 0.28).clamp(-1.0, 1.0);
        pcm.push((mixed * i16::MAX as f32) as i16);
    }
    let data_len = (pcm.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for sample in pcm {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

fn cached(kind: Sound) -> &'static [u8] {
    match kind {
        Sound::Success => {
            static BUFFER: OnceLock<Vec<u8>> = OnceLock::new();
            BUFFER.get_or_init(|| synthesize(Sound::Success))
        }
        Sound::Notify => {
            static BUFFER: OnceLock<Vec<u8>> = OnceLock::new();
            BUFFER.get_or_init(|| synthesize(Sound::Notify))
        }
        Sound::Error => {
            static BUFFER: OnceLock<Vec<u8>> = OnceLock::new();
            BUFFER.get_or_init(|| synthesize(Sound::Error))
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(psz_sound: *const u16, hmod: isize, fdw_sound: u32) -> i32;
    }
    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_MEMORY: u32 = 0x0004;

    pub fn play(wav: &'static [u8]) {
        // The buffer is stored in a OnceLock and lives for the whole process,
        // which satisfies SND_MEMORY | SND_ASYNC.
        unsafe {
            PlaySoundW(
                wav.as_ptr() as *const u16,
                0,
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    pub fn play(_wav: &'static [u8]) {}
}

/// Plays a notification sound when enabled in Preferences.
pub fn play(kind: Sound, enabled: bool) {
    if enabled {
        platform::play(cached(kind));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_wav_has_valid_header() {
        for kind in [Sound::Success, Sound::Notify, Sound::Error] {
            let wav = synthesize(kind);
            assert!(wav.len() > 100);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[12..16], b"fmt ");
            let data_len = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(wav.len(), 44 + data_len);
        }
    }
}
