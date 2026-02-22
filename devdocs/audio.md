# Audio Playback with rodio

> **Crate:** `rodio 0.22` **Source:** https://docs.rs/rodio/0.22.0

## Overview

`rodio` handles audio playback. It bundles `symphonia` by default, which decodes
OGG Vorbis, WAV, MP3, and FLAC without extra feature flags.

All rodio playback is blocking (`sleep_until_end`), so it must run inside
`tokio::task::spawn_blocking` in a COSMIC applet.

## Basic Playback

```rust
let Ok(handle) = rodio::DeviceSinkBuilder::open_default_sink() else {
    return;
};

let file = std::fs::File::open("sound.ogg")?;
let source = rodio::Decoder::try_from(file)?;

let player = rodio::Player::connect_new(handle.mixer());
player.append(source);
player.sleep_until_end(); // blocks until done
```

- `DeviceSinkBuilder::open_default_sink()` opens the system default audio output
- `Decoder::try_from(file)` auto-detects format from file contents
- `Player::connect_new(mixer)` creates a player attached to the output
- `sleep_until_end()` blocks the current thread until playback finishes

## Procedural Tone Generation

For fallback sounds without embedding audio files:

```rust
use rodio::source::SineWave;
use rodio::source::Source;
use std::time::Duration;

let source = SineWave::new(440.0)           // frequency in Hz
    .take_duration(Duration::from_millis(200))  // clip length
    .fade_in(Duration::from_millis(20))         // avoid click at start
    .amplify(0.3);                              // volume (0.0 - 1.0)

let player = rodio::Player::connect_new(handle.mixer());
player.append(source);
player.sleep_until_end();
```

The `Source` trait import is required for `.take_duration()`, `.fade_in()`, and
`.amplify()` even though the trait isn't named directly.

### Useful frequencies

| Tone character | Frequency  |
| -------------- | ---------- |
| Low / relaxing | 440 Hz     |
| Neutral        | 550-660 Hz |
| High / alert   | 880 Hz     |

## Custom User Sounds via XDG

Use `dirs::data_local_dir()` (`dirs` crate) to resolve `~/.local/share` on Linux
(respects `XDG_DATA_HOME`). Place user-overridable sounds at:

```
~/.local/share/{APP_ID}/sounds/{event-name}.{ext}
```

Resolution pattern — try each supported extension in order:

```rust
const EXTENSIONS: &[&str] = &["ogg", "wav", "mp3", "flac"];

fn resolve_user_sound(stem: &str) -> Option<PathBuf> {
    let base = dirs::data_local_dir()?.join(APP_ID).join("sounds");

    EXTENSIONS
        .iter()
        .map(|ext| base.join(format!("{stem}.{ext}")))
        .find(|p| p.is_file())
}
```

Don't create the directory — let the user create it when they want custom
sounds.

## Integration with COSMIC Applets

Audio must run inside `spawn_blocking` since it blocks. See
[applet-lifecycle.md](applet-lifecycle.md) for the `Task::perform` +
`spawn_blocking` pattern, including parallel notification + sound.

Typical sound function signature (called inside `spawn_blocking`):

```rust
pub(crate) fn play_sound(event: SoundEvent, config: &Config) {
    if !event.is_enabled(config) {
        return;
    }

    let Ok(handle) = rodio::DeviceSinkBuilder::open_default_sink() else {
        return;
    };

    // Try user custom sound, fall back to procedural tone
    if let Some(path) = resolve_user_sound(event.file_stem()) {
        if let Ok(file) = std::fs::File::open(&path) {
            if let Ok(source) = rodio::Decoder::try_from(file) {
                let player = rodio::Player::connect_new(handle.mixer());
                player.append(source);
                player.sleep_until_end();
                return;
            }
        }
    }

    // Fallback: procedural sine tone
    let source = SineWave::new(440.0)
        .take_duration(Duration::from_millis(200))
        .fade_in(Duration::from_millis(20))
        .amplify(0.3);
    let player = rodio::Player::connect_new(handle.mixer());
    player.append(source);
    player.sleep_until_end();
}
```

All errors are silently dropped — audio failure should never crash the applet.

## References

- [rodio docs](https://docs.rs/rodio/0.22.0)
- [rodio SineWave](https://docs.rs/rodio/0.22.0/rodio/source/struct.SineWave.html)
- [rodio Source trait](https://docs.rs/rodio/0.22.0/rodio/source/trait.Source.html)
- [dirs crate](https://docs.rs/dirs/6.0.0)
