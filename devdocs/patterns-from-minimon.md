# Patterns & Insights from minimon-applet

Real-world patterns observed in
[cosmic-applet-minimon](https://github.com/cosmic-utils/minimon-applet), a
nontrivial COSMIC panel applet with extensive user customization.

---

## 1. Application State Modeling

### Separating config from runtime state

Minimon keeps a clear separation between two categories of state:

```
struct Minimon {
    // --- Framework state ---
    core: Core,
    popup: Option<Id>,

    // --- Persisted user config (one struct, written to disk) ---
    config: MinimonConfig,

    // --- Derived/runtime state (never persisted) ---
    cpu: Cpu,
    memory: Memory,
    // ...sensor objects that hold computed data, history buffers, etc.

    // --- Cached computations (recomputed on config change) ---
    data_is_visible: bool,       // derived from config visibility flags
    label_cpu_width: Option<f32>, // recomputed when font/config changes
}
```

**Key insight:** Runtime state objects (sensors) each hold their _own copy_ of
the relevant config sub-struct. When `ConfigChanged` arrives, the app calls
`sensor.update_config(&new_config)` on each, pushing config down. This means
each sensor can derive internal state from config without reaching back up to
the app.

### Flat config, nested runtime

The `MinimonConfig` struct is a flat, serializable blob with
`CosmicConfigEntry`. But runtime objects have rich internal state (history
buffers, parsed data, cached SVG color strings). The config is the "source of
truth for user intent"; the runtime objects are the "current computed state."

**Takeaway for pomo:** If pomo gains more user-facing settings (e.g.,
notification style, color theming), the pattern of having a single flat `Config`
struct + derived runtime state works well. The `ConfigField` enum approach pomo
already uses for granular updates is similar to minimon's many `Toggle*` /
`Set*` message variants.

---

## 2. Config Change Flow

### The "mutate config, save, propagate" cycle

Every settings change in minimon follows a strict pattern:

```rust
Message::ToggleCpuChart(toggled) => {
    self.config.cpu.show_chart(toggled);  // 1. mutate config
    self.save_config();                    // 2. persist to disk
}
```

Then the _watcher subscription_ fires `ConfigChanged`, which calls
`config_changed()` to propagate the new config to all runtime objects:

```rust
fn config_changed(&mut self, config: &MinimonConfig) {
    self.config = config.clone();
    self.cpu.update_config(&config.cpu, rr);
    self.memory.update_config(&config.memory, rr);
    // ...etc
    self.data_is_visible = /* recompute derived state */;
}
```

**Why this works:** The `core.watch_config()` subscription detects changes to
the config directory on disk. Even if _this_ applet instance wrote the change,
the watcher fires back, ensuring all derived state stays consistent.

**Caveat:** This means every config mutation round-trips through the filesystem.
For a panel applet this is fine (settings changes are infrequent).

### Panel-type-aware config IDs

Minimon uses _different config IDs_ depending on panel placement:

```rust
match self.core.applet.panel_type {
    PanelType::Panel => APP_ID_PANEL,   // "-panel" suffix
    PanelType::Dock  => APP_ID_DOCK,    // "-dock" suffix
    PanelType::Other(_) => APP_ID_OTHER,
}
```

This allows the same applet to have different settings when placed in the panel
vs. dock. **Pomo probably doesn't need this** but it's worth knowing the pattern
exists.

---

## 3. Subscription Patterns

### Multiple subscriptions via `Subscription::batch`

```rust
fn subscription(&self) -> Subscription<Message> {
    let mut subs = vec![
        time_subscription(&self.refresh_rate).map(|_| Message::Tick),
        self.core.watch_config(app_id).map(|u| Message::ConfigChanged(Box::new(u.config))),
    ];
    subs.push(slow_time_subscription().map(|_| Message::SlowTimer));
    subs.push(self.core.watch_config("com.system76.CosmicTk")
        .map(|u| Message::ThemeChanged(Box::new(u.config))));
    Subscription::batch(subs)
}
```

**Key patterns:**

- **Multiple timers at different rates:** A fast tick (250-1000ms) for data
  refresh + a slow timer (3s) for checking battery state. Avoid polling
  expensive checks on the fast path.
- **Watching external configs:** `watch_config("com.system76.CosmicTk")` watches
  the _system theme config_ for font changes. Any config key in the COSMIC
  config system can be watched.
- **Arc<AtomicU32> for dynamic tick rate:** The refresh rate is stored in an
  `Arc<AtomicU32>` so the subscription closure can read it without borrowing
  `self`:

  ```rust
  fn time_subscription(tick: &Arc<AtomicU32>) -> Subscription<time::Instant> {
      let atomic = tick.clone();
      let val = atomic.load(atomic::Ordering::Relaxed);
      iced::time::every(Duration::from_millis(u64::from(val)))
  }
  ```

  This lets the user change the tick rate at runtime without restarting the
  subscription. (The `subscription()` method is called every cycle, so the new
  rate takes effect on the next call.)

---

## 4. Settings UI Patterns

### Sub-page navigation in popups

Minimon implements a two-level settings hierarchy within the popup:

```rust
settings_page: Option<SettingsVariant>,
```

- `None` = show the settings overview (list of sensor categories)
- `Some(SettingsVariant::Cpu)` = show the CPU settings sub-page

The "back" button sends `Message::Settings(None)` to return to the overview.

```rust
// Sub-page header with back button
fn sub_page_header(heading, back_label, on_press) -> Element {
    column!(
        icon_button("go-previous-symbolic").label(back_label).on_press(on_press),
        text::title3(heading)
    )
}
```

**Takeaway for pomo:** If pomo needs more settings pages (e.g., "Timing",
"Sounds", "Appearance"), this `Option<SettingsPage>` pattern is simple and
effective. No router needed.

### "go-next" list items

For the settings overview, minimon builds tappable list rows with a right-arrow
icon:

```rust
fn go_next_with_item(description, item, msg) -> Element {
    settings::item_row(vec![
        text::body(description).into(),
        horizontal_space().into(),
        row!(item, icon("go-next-symbolic")).into(),
    ])
    .apply(container).class(Container::List)
    .apply(button::custom).class(Button::Transparent)
    .on_press_maybe(msg)
}
```

This uses `settings::item_row` (not `settings::item`) for custom content, then
wraps in a transparent button for click handling.

### Settings item with toggler

Most settings use the standard pattern:

```rust
settings::item(
    fl!("enable-chart"),
    toggler(config.chart_visible()).on_toggle(Message::ToggleCpuChart),
)
```

### Dropdown for enum selection

```rust
widget::dropdown(&self.graph_options, selected_index, |idx| {
    Message::SelectGraphType(DeviceKind::Memory, idx.into())
})
```

The options list is `Vec<&'static str>` (leaked from i18n), and the selected
value is `Option<usize>` (index into the list). This avoids lifetime issues with
dropdown items.

### Slider with labels

```rust
settings::item(
    fl!("settings-panel-spacing"),
    row!(
        text::body(fl!("settings-small")),
        widget::slider(1..=6, current_value, Message::PanelSpacing).width(100),
        text::body(fl!("settings-large")),
    ).align_y(Center).spacing(8),
)
```

---

## 5. `LazyLock` Pattern for Static UI Data

Minimon uses `LazyLock` extensively for data that must have `'static` lifetime
(required by dropdowns, settings lists, etc.):

```rust
pub static SETTINGS_CPU_CHOICE: LazyLock<&'static str> =
    LazyLock::new(|| fl!("settings-cpu").leak());
```

The `.leak()` call on the i18n string turns a `String` into `&'static str`. This
is intentional: these strings live for the entire process lifetime anyway.

**Where this matters:** Any widget that takes `&[&str]` for options (dropdowns,
segmented buttons) needs `'static` strings. The `LazyLock + leak` pattern is the
canonical way to do this in COSMIC applets.

---

## 6. Panel View Rendering

### Conditional element composition

The `view()` method builds a `Vec<Element>` conditionally based on what's
enabled:

```rust
let mut elements: Vec<Element<Message>> = Vec::new();
for content in &self.config.content_order.order {
    match content {
        ContentType::CpuUsage => elements.extend(self.cpu_panel_ui(horizontal)),
        ContentType::MemoryUsage => elements.extend(self.memory_panel_ui(horizontal)),
        // ...
    }
}
```

Each `*_panel_ui()` method returns a `VecDeque<Element>` (not a single element)
because a sensor might contribute both a label and a chart, or nothing at all.

### Horizontal vs. vertical layout awareness

`view()` checks `self.core.applet.anchor` to determine layout direction:

```rust
let horizontal = matches!(
    self.core.applet.anchor,
    PanelAnchor::Top | PanelAnchor::Bottom
);

if horizontal {
    Row::from_vec(elements).align_y(Center).spacing(spacing).into()
} else {
    Column::from_vec(elements).align_x(Center).spacing(spacing).into()
}
```

Every panel-facing method takes `horizontal: bool` to adjust its layout.

### Fallback to icon when nothing is visible

```rust
if !self.data_is_visible {
    return self.core.applet.icon_button(ICON)
        .on_press(Message::TogglePopup)
        .into();
}
```

When all charts/labels are disabled, the applet falls back to a simple icon.

### Wrapping in autosize + custom button

The full panel view wraps all elements in a custom-styled button (for click
handling) inside `autosize`:

```rust
let button = widget::button::custom(wrapper)
    .padding(if horizontal {
        [0, self.core.applet.suggested_padding(true).1]
    } else {
        [self.core.applet.suggested_padding(true).0, 0]
    })
    .class(cosmic::theme::Button::AppletIcon)
    .on_press(Message::TogglePopup);

autosize::autosize(container(button), AUTOSIZE_MAIN_ID.clone())
    .limits(limits)
    .into()
```

---

## 7. Popup Window Rendering

### Size limits on popups

```rust
let limits = Limits::NONE
    .max_width(420.0)
    .min_width(360.0)
    .min_height(200.0)
    .max_height(600.0);

self.core.applet.popup_container(content.apply(cosmic::widget::scrollable))
    .limits(limits)
    .into()
```

The popup content is wrapped in `scrollable` before being passed to
`popup_container`. This handles overflow gracefully.

### Popup open/close

```rust
// Open
let new_id = Id::unique();
self.popup.replace(new_id);
let popup_settings = self.core.applet
    .get_popup_settings(main_id, new_id, None, None, None);
return get_popup(popup_settings);

// Close
if let Some(p) = self.popup.take() {
    return destroy_popup(p);
}
```

---

## 8. Macro for Repetitive Config Structs

Minimon uses `macro_rules!` to generate per-sensor config structs that all share
common fields:

```rust
macro_rules! make_config {
    ($name:ident { $($extra:tt)* }) => {
        #[derive(Debug, Clone, Serialize, Deserialize, CosmicConfigEntry, PartialEq)]
        #[version = 1]
        pub struct $name {
            chart_visible: bool,
            label_visible: bool,
            pub chart: ChartKind,
            colors: Colors,
            $($extra)*
        }
        impl $name {
            pub fn visible(&self) -> bool { ... }
            pub fn chart_visible(&self) -> bool { ... }
            // ...shared methods
        }
    };
}

make_config!(CpuConfig {
    pub no_decimals: bool,
    pub bar_width: u16,
});
```

**Takeaway:** If pomo accumulates config structs with shared fields (e.g.,
multiple notification configs that all have `enabled: bool`, `sound: bool`),
this macro pattern avoids boilerplate.

---

## 9. Selective Update (Performance)

### Only update visible sensors

```rust
fn refresh_stats(&mut self) {
    let all = self.popup.is_some(); // update everything if popup is open

    if all || self.config.cpu.visible() {
        self.cpu.update();
    }
    if all || self.config.memory.visible() {
        self.memory.update();
    }
    // ...
}
```

When the popup is open (showing detailed stats), all sensors update. When
closed, only sensors with visible charts/labels in the panel update.

**Takeaway for pomo:** If pomo ever has expensive computations on tick, guard
them with visibility/relevance checks.

---

## 10. Miscellaneous Useful Patterns

### `BoolMask::is_true()` for toggler values

Minimon imports `cosmic_theme::palette::bool_mask::BoolMask` and uses
`.is_true()` on toggler callback values. This is because the toggler callback
receives a type that implements `BoolMask`, not a plain `bool`.

### `Box<MinimonConfig>` in messages

Large config structs are boxed when sent as messages to avoid large enum variant
sizes:

```rust
Message::ConfigChanged(Box<MinimonConfig>),
Message::ThemeChanged(Box<cosmic::config::CosmicTk>),
```

### SVG icon from bytes

```rust
let icon = widget::icon::from_svg_bytes(svg_string.as_bytes().to_vec())
    .symbolic(false);
Container::new(icon.icon().height(Length::Fill).width(Length::Fill))
```

This renders dynamically-generated SVG strings as icons. Useful for charts but
could also be used for any dynamic vector graphic in the panel.

### Suggested size and padding from the panel

```rust
let size = self.core.applet.suggested_size(false); // (height, width)
let padding = self.core.applet.suggested_padding(true);
```

These adapt to the panel size (XS through XL). Always use these rather than
hardcoded sizes for panel-facing elements.

### Font-size scaling by panel size

```rust
fn label_font_size(&self) -> u16 {
    match self.core.applet.size {
        Size::PanelSize(PanelSize::XL) => self.config.label_size_default + 5,
        Size::PanelSize(PanelSize::L)  => self.config.label_size_default + 3,
        Size::PanelSize(PanelSize::M)  => self.config.label_size_default + 2,
        Size::PanelSize(PanelSize::S)  => self.config.label_size_default + 1,
        Size::PanelSize(PanelSize::XS) => self.config.label_size_default,
        _ => self.config.label_size_default,
    }
}
```

### `Row::from_vec` / `Column::from_vec` for dynamic element lists

When the number of children is determined at runtime, use `from_vec` instead of
the `row!` / `column!` macros:

```rust
let elements: Vec<Element<Message>> = /* built conditionally */;
Row::from_vec(elements).align_y(Center).spacing(spacing).into()
```

### Symbolic icons from system icon theme

```rust
widget::icon::from_name("go-previous-symbolic").size(16).icon()
widget::icon::from_name("pan-up-symbolic").size(5)
```

These reference icons from the system's icon theme. The `"*-symbolic"` suffix
gets you monochrome icons that adapt to the theme.
