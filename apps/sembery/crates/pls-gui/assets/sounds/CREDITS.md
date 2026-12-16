# Sound credits

All bundled UI sounds are from **Interface Sounds** by Kenney (https://kenney.nl), licensed under **Creative Commons Zero (CC0 1.0)** — public domain, no attribution required (credit is appreciated).

- Pack page: https://kenney.nl/assets/interface-sounds
- License: https://creativecommons.org/publicdomain/zero/1.0/
- Author: Kenney (www.kenney.nl)
- Files: 32 unmodified OGG Vorbis clips copied from `Audio/` in the pack (~216 KB total).

Every sound event offers the option **None** plus the eight clips listed for it in the app (Settings > Sound). The four default selections are `click_001` (Tap), `confirmation_001` (Success), `pluck_001` (Notify) and `error_001` (Error).

| Event | Bundled file | Original file in pack | Size |
| --- | --- | --- | --- |
| Tap | `click_001.ogg` | `Audio/click_001.ogg` | 4.8 KB |
| Tap | `click_002.ogg` | `Audio/click_002.ogg` | 4.2 KB |
| Tap | `click_003.ogg` | `Audio/click_003.ogg` | 4.3 KB |
| Tap | `click_004.ogg` | `Audio/click_004.ogg` | 4.4 KB |
| Tap | `click_005.ogg` | `Audio/click_005.ogg` | 4.3 KB |
| Tap | `tick_001.ogg` | `Audio/tick_001.ogg` | 4.4 KB |
| Tap | `tick_002.ogg` | `Audio/tick_002.ogg` | 4.4 KB |
| Tap | `tick_004.ogg` | `Audio/tick_004.ogg` | 4.9 KB |
| Success | `confirmation_001.ogg` | `Audio/confirmation_001.ogg` | 8.8 KB |
| Success | `confirmation_002.ogg` | `Audio/confirmation_002.ogg` | 13.8 KB |
| Success | `confirmation_003.ogg` | `Audio/confirmation_003.ogg` | 9.3 KB |
| Success | `confirmation_004.ogg` | `Audio/confirmation_004.ogg` | 12.1 KB |
| Success | `glass_001.ogg` | `Audio/glass_001.ogg` | 6 KB |
| Success | `glass_002.ogg` | `Audio/glass_002.ogg` | 4.8 KB |
| Success | `glass_005.ogg` | `Audio/glass_005.ogg` | 6.1 KB |
| Success | `bong_001.ogg` | `Audio/bong_001.ogg` | 4.7 KB |
| Notify | `pluck_001.ogg` | `Audio/pluck_001.ogg` | 6.2 KB |
| Notify | `pluck_002.ogg` | `Audio/pluck_002.ogg` | 6.8 KB |
| Notify | `select_001.ogg` | `Audio/select_001.ogg` | 5.3 KB |
| Notify | `select_003.ogg` | `Audio/select_003.ogg` | 6.7 KB |
| Notify | `select_004.ogg` | `Audio/select_004.ogg` | 6.7 KB |
| Notify | `drop_002.ogg` | `Audio/drop_002.ogg` | 6.3 KB |
| Notify | `toggle_001.ogg` | `Audio/toggle_001.ogg` | 7.2 KB |
| Notify | `toggle_004.ogg` | `Audio/toggle_004.ogg` | 6.5 KB |
| Error | `error_001.ogg` | `Audio/error_001.ogg` | 7.2 KB |
| Error | `error_002.ogg` | `Audio/error_002.ogg` | 7.2 KB |
| Error | `error_004.ogg` | `Audio/error_004.ogg` | 6.2 KB |
| Error | `error_005.ogg` | `Audio/error_005.ogg` | 7.1 KB |
| Error | `error_006.ogg` | `Audio/error_006.ogg` | 8.1 KB |
| Error | `error_007.ogg` | `Audio/error_007.ogg` | 10 KB |
| Error | `question_002.ogg` | `Audio/question_002.ogg` | 9.2 KB |
| Error | `question_003.ogg` | `Audio/question_003.ogg` | 8 KB |

The clips are decoded once to 16-bit mono WAV in memory at first use (`src/sounds.rs`, pure-Rust `lewton` decoder) and played asynchronously through Windows `winmm!PlaySoundW`; no audio is fetched at runtime, and the app is silent unless the user enables **Sound notifications** in Settings (off by default) or presses a **Play** preview button.
