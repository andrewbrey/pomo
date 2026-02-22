# libcosmic Cargo Feature Flags

> **Crate:** `libcosmic v1.0.0` (git rev `384e8f6e`) **Source:**
> `libcosmic/Cargo.toml`

## Default Features

```toml
default = ["dbus-config", "multi-window", "a11y"]
```

## Feature Reference

| Feature           | Purpose                                                    | Pulls in                                                                              |
| ----------------- | ---------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `a11y`            | Accessibility / screen reader support                      | `iced/a11y`, `iced_accessibility`                                                     |
| `applet`          | Panel applet support (required for applets)                | `autosize`, `winit`, `wayland`, `tokio`, `cosmic-panel-config`, `ron`, `multi-window` |
| `applet-token`    | Applet token support                                       | `applet`                                                                              |
| `dbus-config`     | Use cosmic-settings-daemon for config watching on Linux    | (none)                                                                                |
| `multi-window`    | Support for multiple application windows (popups, dialogs) | (none)                                                                                |
| `winit`           | Windowing support via winit (X11, Windows, Mac, Redox)     | (none)                                                                                |
| `wayland`         | Wayland support for winit                                  | (none)                                                                                |
| `tokio`           | Tokio async runtime                                        | `tokio`, `ashpd?/tokio`, ...                                                          |
| `smol`            | smol async runtime (alternative to tokio)                  | `smol`, `iced/smol`, ...                                                              |
| `single-instance` | Prevent multiple instances of the app                      | `zbus/blocking-api`, `ron`                                                            |
| `wgpu`            | GPU-accelerated rendering                                  | (heavy; skip for applets to save memory)                                              |
| `about`           | About dialog widget                                        | (none)                                                                                |
| `animated-image`  | Animated image (GIF) support                               | `async-fs`, `image/gif`, ...                                                          |
| `debug`           | Debug rendering overlay                                    | `iced/debug`                                                                          |
| `desktop`         | Desktop file helpers and process spawning                  | `process`, `freedesktop-desktop-entry`, ...                                           |
| `rfd`             | Native file dialogs                                        | `rfd`                                                                                 |
| `serde-keycode`   | Keycode serialization                                      | `iced_core/serde`                                                                     |
| `process`         | Process spawning helpers                                   | `libc`, `rustix`                                                                      |
| `pipewire`        | PipeWire support (with ashpd)                              | `ashpd/pipewire`                                                                      |

## Recommended: Panel Applet

```toml
[dependencies.libcosmic]
git = "https://github.com/pop-os/libcosmic.git"
features = [
    "applet",          # core applet support
    "a11y",            # accessibility
    "dbus-config",     # config watching via settings daemon
    "multi-window",    # popup windows
    "single-instance", # prevent duplicate instances
    "tokio",           # async runtime
    "winit",           # windowing
    "wayland",         # wayland support
    # "wgpu",          # skip for applets to reduce memory (~30MB saved)
]
```

### Notes

- **Skip `wgpu` for applets.** Software rendering (`tiny-skia`) is the default
  without it. Applets are small enough that GPU acceleration isn't needed, and
  skipping it saves significant memory.
- **`applet` already implies** `autosize`, `winit`, `wayland`, `tokio`,
  `multi-window`, `ron`, `cosmic-panel-config`. Adding them explicitly is
  redundant but harmless and documents intent.
- **`dbus-config`** enables watching config via cosmic-settings-daemon (D-Bus).
  Without it, config watching falls back to filesystem notify. The D-Bus path is
  preferred on COSMIC desktop.
- **`a11y`** changes widget constructor signatures. For example, `spin_button`
  takes an extra `name` parameter when `a11y` is enabled. It's a default feature
  but worth noting since it affects API.

## References

- [libcosmic Cargo.toml](https://github.com/pop-os/libcosmic/blob/master/Cargo.toml)
  (canonical feature list)
