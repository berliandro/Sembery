# Sound credits

The four bundled UI sounds are from **Interface Sounds** by Kenney (https://kenney.nl), licensed under **Creative Commons Zero (CC0 1.0)** — public domain, no attribution required (credit is appreciated).

- Pack page: https://kenney.nl/assets/interface-sounds
- License: https://creativecommons.org/publicdomain/zero/1.0/
- Author: Kenney (www.kenney.nl)

| App sound | File | Original file in pack |
| --- | --- | --- |
| Tap | `tap.ogg` | `Audio/click_001.ogg` |
| Success | `success.ogg` | `Audio/confirmation_001.ogg` |
| Notify | `notify.ogg` | `Audio/pluck_001.ogg` |
| Error | `error.ogg` | `Audio/error_001.ogg` |

The OGG Vorbis files are bundled unmodified. They are decoded to 16-bit mono WAV in memory at first use (`src/sounds.rs`, pure-Rust decoder) and played asynchronously through Windows `winmm!PlaySoundW`; no audio is fetched at runtime and no audio plays unless the user enables **Sound notifications** in Preferences (off by default).
