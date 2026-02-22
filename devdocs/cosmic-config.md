# cosmic-config: Configuration System

> **Crate:** `cosmic-config v1.0.0` (from libcosmic git rev `384e8f6e`)
> **Source:**
> `~/.cargo/git/checkouts/libcosmic-*/384e8f6/cosmic-config/src/lib.rs` **Derive
> macro:**
> `~/.cargo/git/checkouts/libcosmic-*/384e8f6/cosmic-config-derive/src/lib.rs`

## Overview

`cosmic-config` is a filesystem-backed configuration system. Each config field
is stored as a separate file in RON format. It supports:

- Per-field reads and writes (no monolithic config file)
- Atomic writes via transactions
- File watching for live config updates (via `notify` crate or D-Bus settings
  daemon)
- System defaults with user overrides

## File Layout

```
~/.config/cosmic/{app_id}/v{version}/{field_name}
```

Example for `com.github.andrewbrey.Pomo` with `VERSION = 1`:

```
~/.config/cosmic/com.github.andrewbrey.Pomo/v1/work_duration_secs
~/.config/cosmic/com.github.andrewbrey.Pomo/v1/short_break_secs
~/.config/cosmic/com.github.andrewbrey.Pomo/v1/long_break_secs
~/.config/cosmic/com.github.andrewbrey.Pomo/v1/sessions_before_long_break
```

Each file contains a single RON value (e.g., `1500` for `work_duration_secs`).

System defaults (read-only) live under XDG data dirs:

```
/usr/share/cosmic/{app_id}/v{version}/{field_name}
```

## Defining a Config Struct

```rust
use cosmic::cosmic_config::cosmic_config_derive::CosmicConfigEntry;
use cosmic::cosmic_config::CosmicConfigEntry;

#[derive(Debug, Clone, CosmicConfigEntry, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    pub work_duration_secs: u64,
    pub short_break_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            work_duration_secs: 1500,
            short_break_secs: 300,
        }
    }
}
```

Requirements:

- Must `impl Default` (used as fallback when fields are missing)
- `#[version = N]` sets `Config::VERSION` and the `vN` directory component
- Fields must implement `serde::Serialize + serde::DeserializeOwned + PartialEq`

## What `CosmicConfigEntry` Generates

The derive macro generates three things:

### 1. The `CosmicConfigEntry` trait impl

```rust
impl CosmicConfigEntry for Config {
    const VERSION: u64 = 1;

    /// Write all fields to disk in a single transaction
    fn write_entry(&self, config: &cosmic_config::Config) -> Result<(), Error>;

    /// Read all fields from disk, falling back to Default for missing ones
    fn get_entry(config: &cosmic_config::Config) -> Result<Self, (Vec<Error>, Self)>;

    /// Re-read only the named keys from disk, returning which ones changed
    fn update_keys<T: AsRef<str>>(
        &mut self,
        config: &cosmic_config::Config,
        changed_keys: &[T],
    ) -> (Vec<Error>, Vec<&'static str>);
}
```

### 2. Per-field setter methods

For each field `foo: T`, the macro generates:

```rust
impl Config {
    /// Sets `Config::foo` and writes to disk if the value changed.
    /// Returns `Ok(true)` if the value changed and was written.
    pub fn set_foo(
        &mut self,
        config: &cosmic_config::Config,
        value: T,
    ) -> Result<bool, cosmic_config::Error> {
        if self.foo != value {
            self.foo = value;              // updates in-memory FIRST
            ConfigSet::set(config, "foo", &self.foo)?; // then writes to disk
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
```

**Key behavior:** The setter updates the in-memory field before writing to disk.
If the disk write fails, the in-memory value is still updated (assignment
happens before `?`).

## Config Handle (`cosmic_config::Config`)

The `cosmic_config::Config` struct is the handle for reading/writing. It holds
filesystem paths.

```rust
// Create a handle (creates the config directory if missing)
let handle = cosmic_config::Config::new("com.example.MyApp", Config::VERSION)?;

// System-only handle (read-only, no user path)
let sys = cosmic_config::Config::system("com.example.MyApp", Config::VERSION)?;

// State handle (for frequently-changing data, uses XDG state dir)
let state = cosmic_config::Config::new_state("com.example.MyApp", 1)?;
```

## Reading Config

```rust
// Read entire struct
let config = Config::get_entry(&handle)?;
// or with fallback on partial errors:
let config = match Config::get_entry(&handle) {
    Ok(config) => config,
    Err((_errors, config)) => config, // partial config with defaults for failed fields
};

// Read a single key
use cosmic::cosmic_config::ConfigGet;
let value: u64 = handle.get("work_duration_secs")?;
```

## Writing Config

### Single field (via generated setter)

```rust
// Updates in-memory AND writes to disk
config.set_work_duration_secs(&handle, 1500)?;
```

### Single field (low-level)

```rust
use cosmic::cosmic_config::ConfigSet;
handle.set("work_duration_secs", 1500u64)?;
```

Note: low-level `set` does NOT update your in-memory struct. Use the generated
setters when possible.

### Batch write (transaction)

```rust
let tx = handle.transaction();
tx.set("work_duration_secs", 1500u64)?;
tx.set("short_break_secs", 300u64)?;
tx.commit()?; // atomic write of all queued changes
```

### Full struct write

```rust
config.write_entry(&handle)?; // writes all fields in a transaction
```

## Watching Config

In a COSMIC application, use `Core::watch_config` in the `subscription()`
method:

```rust
fn subscription(&self) -> Subscription<Self::Message> {
    self.core()
        .watch_config::<Config>(Self::APP_ID)
        .map(|update| Message::UpdateConfig(update.config))
}
```

This requires the `dbus-config` feature for D-Bus-based watching (via
`cosmic-settings-daemon`). Without it, falls back to filesystem `notify`
watching.

The `Update<T>` struct:

```rust
pub struct Update<T> {
    pub errors: Vec<Error>,
    pub keys: Vec<&'static str>,  // which keys changed
    pub config: T,                 // the full updated config
}
```

## Typical Applet Pattern

```rust
pub struct AppModel {
    config: Config,
    config_handle: Option<cosmic_config::Config>,
    // ...
}

fn init(core: Core, _flags: ()) -> (Self, Task<...>) {
    let config_handle = cosmic_config::Config::new(Self::APP_ID, Config::VERSION).ok();
    let config = config_handle
        .as_ref()
        .map(|h| match Config::get_entry(h) {
            Ok(c) => c,
            Err((_, c)) => c,
        })
        .unwrap_or_default();

    // Store the handle for later writes
    (AppModel { config, config_handle, .. }, Task::none())
}

// In update():
Message::SetSomething(value) => {
    if let Some(h) = &self.config_handle {
        let _ = self.config.set_something(h, value);
    } else {
        self.config.something = value;
    }
}
```

## Adding New Config Fields (No Version Bump)

New fields can be added to an existing config struct without bumping
`#[version]`. The `get_entry` generated code reads each field independently from
its own file and falls back to `Default::default()` when a file is missing.
Missing fields produce an `Error::NotFound` pushed to the errors vec, but the
default value is kept.

```rust
// Before
#[derive(Debug, Clone, CosmicConfigEntry, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    pub work_duration_secs: u64,
}

// After — still version 1, existing users keep their work_duration_secs
#[derive(Debug, Clone, CosmicConfigEntry, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    pub work_duration_secs: u64,
    pub sound_enabled: bool,       // new — defaults to true for existing users
}
```

The `init` pattern already handles this via `Err((_errors, config)) => config`.

**When to bump version:** Only bump when removing or renaming fields, or
changing a field's type. Bumping creates a new `v{N}` directory and existing
user settings are abandoned (all fields reset to defaults).

## References

- Source:
  [cosmic-config crate](https://github.com/pop-os/libcosmic/tree/master/cosmic-config)
- Derive macro:
  [cosmic-config-derive](https://github.com/pop-os/libcosmic/tree/master/cosmic-config-derive)
- File format: [RON (Rusty Object Notation)](https://github.com/ron-rs/ron)
- Atomic writes: uses `atomicwrites` crate with `AllowOverwrite`
