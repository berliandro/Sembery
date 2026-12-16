//! Bundled UI sounds (Kenney Interface Sounds, CC0 1.0).
//
//! 32 small OGG Vorbis clips live in `assets/sounds/` (see `CREDITS.md`).
//! Every sound event (Tap, Success, Notify, Error) offers eight clips plus
//! `None` in Settings. Clips are decoded once, in memory, to 16-bit mono WAV
//! with the pure-Rust `lewton` decoder and played asynchronously on Windows via
//! winmm's `PlaySoundW`. Nothing is fetched at runtime; sound notifications are
//! off by default and non-Windows builds are a silent no-op.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use lewton::inside_ogg::OggStreamReader;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEvent {
    Tap,
    Success,
    Notify,
    Error,
}

impl SoundEvent {
    pub const ALL: [SoundEvent; 4] = [
        SoundEvent::Tap,
        SoundEvent::Success,
        SoundEvent::Notify,
        SoundEvent::Error,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SoundEvent::Tap => "Tap",
            SoundEvent::Success => "Success",
            SoundEvent::Notify => "Notify",
            SoundEvent::Error => "Error",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            SoundEvent::Tap => "Button, chip and navigation clicks",
            SoundEvent::Success => "Saved, copied or completed action",
            SoundEvent::Notify => "Neutral information and hints",
            SoundEvent::Error => "Validation or action failed",
        }
    }

    pub fn options(self) -> &'static [SoundOption] {
        match self {
            SoundEvent::Tap => &TAP_OPTIONS,
            SoundEvent::Success => &SUCCESS_OPTIONS,
            SoundEvent::Notify => &NOTIFY_OPTIONS,
            SoundEvent::Error => &ERROR_OPTIONS,
        }
    }

    pub fn default_id(self) -> &'static str {
        match self {
            SoundEvent::Tap => "click_001",
            SoundEvent::Success => "confirmation_001",
            SoundEvent::Notify => "pluck_001",
            SoundEvent::Error => "error_001",
        }
    }

    pub fn is_valid(self, id: &str) -> bool {
        self.options().iter().any(|option| option.id == id)
    }
}

pub struct SoundOption {
    pub id: &'static str,
    pub label: &'static str,
    ogg: &'static [u8],
}

macro_rules! sound_option {
    ($id:literal, $label:literal) => {
        SoundOption {
            id: $id,
            label: $label,
            ogg: include_bytes!(concat!("../assets/sounds/", $id, ".ogg")),
        }
    };
}

static TAP_OPTIONS: [SoundOption; 8] = [
    sound_option!("click_001", "Click 1"),
    sound_option!("click_002", "Click 2"),
    sound_option!("click_003", "Click 3"),
    sound_option!("click_004", "Click 4"),
    sound_option!("click_005", "Click 5"),
    sound_option!("tick_001", "Tick 1"),
    sound_option!("tick_002", "Tick 2"),
    sound_option!("tick_004", "Tick 3"),
];

static SUCCESS_OPTIONS: [SoundOption; 8] = [
    sound_option!("confirmation_001", "Confirm 1"),
    sound_option!("confirmation_002", "Confirm 2"),
    sound_option!("confirmation_003", "Confirm 3"),
    sound_option!("confirmation_004", "Confirm 4"),
    sound_option!("glass_001", "Glass 1"),
    sound_option!("glass_002", "Glass 2"),
    sound_option!("glass_005", "Glass 3"),
    sound_option!("bong_001", "Bong"),
];

static NOTIFY_OPTIONS: [SoundOption; 8] = [
    sound_option!("pluck_001", "Pluck 1"),
    sound_option!("pluck_002", "Pluck 2"),
    sound_option!("select_001", "Select 1"),
    sound_option!("select_003", "Select 3"),
    sound_option!("select_004", "Select 4"),
    sound_option!("drop_002", "Drop"),
    sound_option!("toggle_001", "Toggle 1"),
    sound_option!("toggle_004", "Toggle 4"),
];

static ERROR_OPTIONS: [SoundOption; 8] = [
    sound_option!("error_001", "Error 1"),
    sound_option!("error_002", "Error 2"),
    sound_option!("error_004", "Error 4"),
    sound_option!("error_005", "Error 5"),
    sound_option!("error_006", "Error 6"),
    sound_option!("error_007", "Error 7"),
    sound_option!("question_002", "Question 1"),
    sound_option!("question_003", "Question 2"),
];

static ENABLED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Default)]
struct Selection {
    tap: Option<&'static str>,
    success: Option<&'static str>,
    notify: Option<&'static str>,
    error: Option<&'static str>,
}

static SELECTED: OnceLock<Mutex<Selection>> = OnceLock::new();

fn resolve(event: SoundEvent, id: Option<&str>) -> Option<&'static str> {
    let id = id?;
    event
        .options()
        .iter()
        .find(|option| option.id == id)
        .map(|option| option.id)
}

/// Installs the per-event sound choices from Preferences. `None` means the
/// event is silent; unknown ids fall back to that event's default clip.
pub fn configure(
    tap: Option<&str>,
    success: Option<&str>,
    notify: Option<&str>,
    error: Option<&str>,
) {
    let selection = Selection {
        tap: tap
            .and_then(|id| resolve(SoundEvent::Tap, Some(id)))
            .or_else(|| tap.map(|_| SoundEvent::Tap.default_id())),
        success: success
            .and_then(|id| resolve(SoundEvent::Success, Some(id)))
            .or_else(|| success.map(|_| SoundEvent::Success.default_id())),
        notify: notify
            .and_then(|id| resolve(SoundEvent::Notify, Some(id)))
            .or_else(|| notify.map(|_| SoundEvent::Notify.default_id())),
        error: error
            .and_then(|id| resolve(SoundEvent::Error, Some(id)))
            .or_else(|| error.map(|_| SoundEvent::Error.default_id())),
    };
    let slot = SELECTED.get_or_init(|| Mutex::new(Selection::default()));
    if let Ok(mut guard) = slot.lock() {
        *guard = selection;
    }
}

fn selected_id(event: SoundEvent) -> Option<&'static str> {
    let slot = SELECTED.get_or_init(|| Mutex::new(Selection::default()));
    let guard = slot.lock().ok()?;
    match event {
        SoundEvent::Tap => guard.tap,
        SoundEvent::Success => guard.success,
        SoundEvent::Notify => guard.notify,
        SoundEvent::Error => guard.error,
    }
}

/// Mirrors the Settings "Sound notifications" toggle for tap feedback.
pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

fn decoded(option: &'static SoundOption) -> &'static [u8] {
    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static [u8]>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(wav) = guard.get(option.id) {
            return wav;
        }
    }
    let wav = decode_to_wav(option.ogg).unwrap_or_default();
    let leaked: &'static [u8] = Box::leak(wav.into_boxed_slice());
    if let Ok(mut guard) = cache.lock() {
        guard.insert(option.id, leaked);
    }
    leaked
}

fn play_option(option: &'static SoundOption) {
    let wav = decoded(option);
    if !wav.is_empty() {
        platform::play(wav);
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
        // Decoded WAV buffers are leaked once in `decoded` and live for the
        // whole process, satisfying SND_MEMORY | SND_ASYNC.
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

/// Plays the sound configured for `event` when notifications are enabled.
pub fn play_event(event: SoundEvent, enabled: bool) {
    if !enabled {
        return;
    }
    let Some(id) = selected_id(event) else {
        return;
    };
    if let Some(option) = event.options().iter().find(|option| option.id == id) {
        play_option(option);
    }
}

/// Plays a specific bundled clip for the Settings preview buttons, regardless
/// of the notification toggle or the current selection.
pub fn preview(id: &str) {
    if let Some(option) = SoundEvent::ALL
        .iter()
        .flat_map(|event| event.options().iter())
        .find(|option| option.id == id)
    {
        play_option(option);
    }
}

/// Subtle tap feedback for buttons, chips and navigation; silent unless sounds
/// are enabled in Preferences and Tap has a clip selected.
pub fn play_tap() {
    if ENABLED.load(Ordering::Relaxed) {
        play_event(SoundEvent::Tap, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_offers_five_to_fifteen_options_plus_none() {
        let mut all_ids = std::collections::HashSet::new();
        for event in SoundEvent::ALL {
            let options = event.options();
            assert!(
                (5..=15).contains(&options.len()),
                "{event:?} offers {} sounds",
                options.len()
            );
            assert!(event.is_valid(event.default_id()));
            assert!(!event.is_valid("none"));
            for option in options {
                assert!(
                    all_ids.insert(option.id),
                    "duplicate option id {}",
                    option.id
                );
            }
        }
    }

    #[test]
    fn bundled_ogg_clips_decode_to_short_mono_wav() {
        for event in SoundEvent::ALL {
            for option in event.options() {
                let ogg = option.ogg;
                assert!(
                    ogg.len() > 1_000 && ogg.len() < 20_000,
                    "{} ogg size {}",
                    option.id,
                    ogg.len()
                );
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
                    (0.005..=0.70).contains(&seconds),
                    "{} duration {seconds}s out of range",
                    option.id
                );
            }
        }
    }
}
