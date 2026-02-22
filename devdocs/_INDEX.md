# COSMIC Development Docs Index

Tactical reference library for building COSMIC desktop applications and panel
applets with libcosmic.

> **Freshness notice:** These docs were written against **libcosmic v1.0.0**
> (git rev `384e8f6e`) and **cosmic-config v1.0.0**. The libcosmic API is
> pre-stable and changes frequently. Verify against source before relying on any
> signature.

## Documents

| File                                                 | Topic                      | Key contents                                                                                                       |
| ---------------------------------------------------- | -------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| [cosmic-config.md](cosmic-config.md)                 | Configuration system       | `CosmicConfigEntry` derive, reading/writing/watching config, file layout, transactions, generated setters          |
| [applet-lifecycle.md](applet-lifecycle.md)           | Panel applet architecture  | `cosmic::Application` trait, TEA pattern, init/view/update/subscription, popup windows, entry point                |
| [widgets.md](widgets.md)                             | Widget reference           | `spin_button`, `settings::section`, `settings::item`, `settings::builder`, `scrollable`, text, buttons, mouse_area |
| [audio.md](audio.md)                                 | Audio playback             | rodio playback, procedural tones, custom user sounds via XDG, COSMIC integration                                   |
| [features.md](features.md)                           | Cargo feature flags        | Which libcosmic features to enable and what they pull in                                                           |
| [patterns-from-minimon.md](patterns-from-minimon.md) | Real-world applet patterns | State/config separation, config change flow, subscription patterns, settings UI, panel rendering, macros           |
| [flatpak-publishing.md](flatpak-publishing.md)       | Flatpak / Flathub publish  | Local build & test, linting, GitHub PR submission, review, verification, requirements, references                  |

## Quick lookup

- **"How do I persist config to disk?"** -> [cosmic-config.md](cosmic-config.md)
  > Writing Config
- **"How do I watch for external config changes?"** ->
  [cosmic-config.md](cosmic-config.md) > Watching Config
- **"How do I create a panel applet?"** ->
  [applet-lifecycle.md](applet-lifecycle.md) > Entry Point
- **"How do I make a clickable panel bar button?"** ->
  [applet-lifecycle.md](applet-lifecycle.md) > Panel Bar Activation Button
- **"How do I add a popup window?"** ->
  [applet-lifecycle.md](applet-lifecycle.md) > Popup Windows
- **"How do I add a numeric spinner?"** -> [widgets.md](widgets.md) > SpinButton
- **"How do I build a settings panel?"** -> [widgets.md](widgets.md) > Settings
  Widgets
- **"How do I make a panel button that resizes dynamically?"** ->
  [applet-lifecycle.md](applet-lifecycle.md) > Dynamic panel button sizing
- **"How do I make a view scrollable?"** -> [widgets.md](widgets.md) >
  Scrollable
- **"How do I play sounds?"** -> [audio.md](audio.md) > Basic Playback
- **"How do I let users customize sounds?"** -> [audio.md](audio.md) > Custom
  User Sounds via XDG
- **"How do I add config fields without breaking existing users?"** ->
  [cosmic-config.md](cosmic-config.md) > Adding New Config Fields

- **"How does a real applet separate config from runtime state?"** ->
  [patterns-from-minimon.md](patterns-from-minimon.md) > Application State
  Modeling
- **"How do I implement sub-page navigation in a popup?"** ->
  [patterns-from-minimon.md](patterns-from-minimon.md) > Sub-page navigation
- **"How do I make dropdowns with i18n strings?"** ->
  [patterns-from-minimon.md](patterns-from-minimon.md) > LazyLock Pattern
- **"How do I adapt panel layout for horizontal vs vertical?"** ->
  [patterns-from-minimon.md](patterns-from-minimon.md) > Panel View Rendering
- **"How do I use multiple subscriptions?"** ->
  [patterns-from-minimon.md](patterns-from-minimon.md) > Subscription Patterns

- **"How do I publish to Flathub?"** ->
  [flatpak-publishing.md](flatpak-publishing.md) > Submission Process
- **"How do I build a flatpak locally?"** ->
  [flatpak-publishing.md](flatpak-publishing.md) > Build & Test Locally
- **"How do I verify my app on Flathub?"** ->
  [flatpak-publishing.md](flatpak-publishing.md) > Post-Publish: Verification

## References

- [libcosmic source](https://github.com/pop-os/libcosmic) (primary reference;
  docs are sparse)
- [libcosmic API docs](https://pop-os.github.io/libcosmic/cosmic/)
  (auto-generated, incomplete)
- [libcosmic book](https://pop-os.github.io/libcosmic-book/) (high-level intro,
  light on config details)
- [cosmic-settings source](https://github.com/pop-os/cosmic-settings)
  (real-world config usage examples)
- [cosmic-term source](https://github.com/pop-os/cosmic-term) (real-world app
  with config)
