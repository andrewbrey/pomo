<p align="center">
  <img src="resources/icons/hicolor/scalable/apps/icon.svg" width="96" alt="Pomo icon" />
</p>

<h1 align="center">Pomo</h1>

<p align="center">
  A <a href="https://github.com/pop-os/cosmic-epoch">COSMIC</a> desktop panel applet implementing the <a href="https://en.wikipedia.org/wiki/Pomodoro_Technique">Pomodoro Technique</a> — timed work sessions separated by short and long breaks.
</p>

## Features

- Configurable work/break durations and session counts
- Live countdown timer displayed in the panel bar
- Desktop notifications at session transitions
- Configurable sound alerts with built-in tones or custom user sounds
- Settings UI accessible from the panel popup

## Installation

A [justfile](./justfile) is included for the
[just](https://github.com/casey/just) command runner.

```sh
just          # build release
just run      # build and run
just install  # install to system
```

## Custom Sounds

Place audio files in `~/.local/share/com.github.andrewbrey.Pomo/sounds/` to
override the built-in tones. Supported formats: OGG, WAV, MP3, FLAC.

Expected filenames (any supported extension):

- `work-complete`
- `short-break-complete`
- `long-break-complete`
- `work-start`
- `pause`
- `resume`

For example,
`~/.local/share/com.github.andrewbrey.Pomo/sounds/work-complete.ogg`.

## Packaging

Vendor dependencies locally with `vendor`, build with `build-vendored`, and use
`rootdir`/`prefix` to control install paths.

```sh
just vendor
just build-vendored
just rootdir=debian/pomo prefix=/usr install
```

Build a source tarball with vendored dependencies by running `just vendor` on
the host before entering the build environment.

## Translators

[Fluent](https://projectfluent.org/) is used for localization. Translation files
live in [i18n/](./i18n). To add a new language, copy the [en](./i18n/en)
directory, rename it to the target
[ISO 639-1 code](https://en.wikipedia.org/wiki/List_of_ISO_639-1_codes), and
translate each message. Untranslated messages may be omitted.

## Development

Install [rustup](https://rustup.rs/) and configure your editor with
[rust-analyzer](https://rust-analyzer.github.io/).

## Acknowledgments

Thanks to the
[cosmic-app-template](https://github.com/pop-os/cosmic-app-template) and
[cosmic-applet-template](https://github.com/edfloreshz/cosmic-applet-template)
projects for providing the repository and project templates that Pomo was built
from.
