//! Bundled UI sounds (Kenney Interface Sounds, CC0 1.0).
//!
//! Four small OGG Vorbis files live in `assets/sounds/` (see `CREDITS.md`).
//! They are decoded once, in memory, to 16-bit mono WAV with the pure-Rust
//! `lewton` decoder and played asynchronously on Windows via winmm's
//! `PlaySoundW`. Nothing is fetched at runtime; sound is off by default in
//! Preferences and non-Windows builds are a silent no-op.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use lewton::inside_ogg::OggStreamReader;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Tap,
    Success,
    Notify,
    Error,
}

static ENABLED: AtomicBool = AtomicBool::new(false);

/// Mirrors the Preferences "Sound notifications" toggle for tap feedback.
pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

fn ogg_bytes(kind: Sound) -> &'static [u8] {
    match kind {
        Sound::Tap => include_bytes!("../assets/sounds/tap.ogg"),
        Sound::Success => include_bytes!("../assets/sounds/success.ogg"),
        Sound::Notify => include_bytes!("../assets/sounds/notify.ogg"),
        Sound::Error => include_bytes!("../assets/sounds/error.ogg"),
    }
}

/// Wraps mono 16-bit PCM samples in a RIFF/WAVE container.
fn wav_from_pcm(sample_rate: u32, pcm: &[i16]) -> Vec<u8> {
    let data_len = (pcm.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for sample in pcm {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

/// Decodes a bundled OGG Vorbis clip into a 16-bit mono WAV buffer.
pub fn decode_to_wav(ogg: &[u8]) -> Result<Vec<u8>, String> {
    let mut reader = OggStreamReader::new(std::io::Cursor::new(ogg))
        .map_err(|error| format!("OGG header: {error}"))?;
    let sample_rate = reader.ident_hdr.audio_sample_rate;
    let channels = usize::from(reader.ident_hdr.audio_channels).max(1);
    let mut pcm: Vec<i16> = Vec::new();
    loop {
        let samples = reader
            .read_dec_packet_itl()
            .map_err(|error| format!("OGG decode: {error}"))?;
        let Some(samples) = samples else {
            break;
        };
        if samples.is_empty() {
            continue;
        }
        if channels == 1 {
            pcm.extend_from_slice(&samples);
        } else {
            for frame in samples.chunks(channels) {
                let sum: i32 = frame.iter().map(|&sample| i32::from(sample)).sum();
                pcm.push((sum / channels as i32) as i16);
            }
        }
    }
    if pcm.is_empty() {
        return Err("OGG clip has no samples".into());
    }
    Ok(wav_from_pcm(sample_rate, &pcm))
}

fn cached(kind: Sound) -> &'static [u8] {
    match kind {
        Sound::Tap => {
            static BUFFER: OnceLock<Vec<u8>> = OnceLock::new();
            BUFFER.get_or_init(|| decode_to_wav(ogg_bytes(Sound::Tap)).unwrap_or_default())
        }
        Sound::Success => {
            static BUFFER: OnceLock<Vec<u8>> = OnceLock::new();
            BUFFER.get_or_init(|| decode_to_wav(ogg_bytes(Sound::Success)).unwrap_or_default())
        }
        Sound::Notify => {
            static BUFFER: OnceLock<Vec<u8>> = OnceLock::new();
            BUFFER.get_or_init(|| decode_to_wav(ogg_bytes(Sound::Notify)).unwrap_or_default())
        }
        Sound::Error => {
            static BUFFER: OnceLock<Vec<u8>> = OnceLock::new();
            BUFFER.get_or_init(|| decode_to_wav(ogg_bytes(Sound::Error)).unwrap_or_default())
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
        // The WAV buffer is stored in a OnceLock and lives for the whole
        // process, which satisfies SND_MEMORY | SND_ASYNC.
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
    if !enabled {
        return;
    }
    let wav = cached(kind);
    if !wav.is_empty() {
        platform::play(wav);
    }
}

/// Subtle tap feedback for buttons, chips and navigation; silent unless sounds
/// are enabled in Preferences.
pub fn play_tap() {
    if ENABLED.load(Ordering::Relaxed) {
        play(Sound::Tap, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_ogg_clips_decode_to_short_mono_wav() {
        for kind in [Sound::Tap, Sound::Success, Sound::Notify, Sound::Error] {
            let ogg = ogg_bytes(kind);
            assert!(ogg.len() > 1_000 && ogg.len() < 20_000, "{kind:?} ogg size");
            let wav = decode_to_wav(ogg).expect("bundled sound decodes");
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[12..16], b"fmt ");
            assert_eq!(u16::from_le_bytes(wav[20..22].try_into().unwrap()), 1);
            assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 1);
            let rate = u32::from_le_bytes(wav[24..28].try_into().unwrap());
            assert_eq!(rate, 44_100);
            assert_eq!(u16::from_le_bytes(wav[34..36].try_into().unwrap()), 16);
            let data_len = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(wav.len(), 44 + data_len);
            let seconds = data_len as f32 / 2.0 / rate as f32;
            assert!(
                (0.02..=0.60).contains(&seconds),
                "{kind:?} duration {seconds}s out of range"
            );
        }
    }
}
