# COSMIC Widget Reference

> **Crate:** `libcosmic v1.0.0` (git rev `384e8f6e`) **Source:**
> `libcosmic/src/widget/` **Import:** `use cosmic::widget;`

This covers widgets used or likely useful for panel applets. Not exhaustive.

## SpinButton

A numeric stepper with increment/decrement buttons.

**Source:** `libcosmic/src/widget/spin_button.rs`

### Constructor

```rust
// Horizontal (default)
widget::spin_button(
    label: impl Into<Cow<str>>,       // display text (typically formatted value)
    name: impl Into<Cow<str>>,        // a11y name (only with "a11y" feature)
    value: T,                          // current value
    step: T,                           // increment/decrement amount
    min: T,                            // minimum allowed
    max: T,                            // maximum allowed
    on_press: impl Fn(T) -> M + 'static, // called with new value after +/-
) -> SpinButton<T, M>

// Vertical variant
widget::vertical_spin_button(/* same args */)
```

**Type constraint:** `T: Copy + Sub<Output = T> + Add<Output = T> + PartialOrd`

Works with: `u8, u16, u32, u64, i8, i16, i32, i64, f32, f64`

### Important: `a11y` feature

With the `a11y` feature enabled (which is a default), the constructor takes an
extra `name` parameter (2nd position). This is a screen-reader name. Without
`a11y`, this parameter is absent. Most COSMIC apps enable `a11y`.

### Example

```rust
widget::spin_button(
    format!("{}", minutes),      // label
    fl!("work-mins"),            // a11y name
    minutes,                     // value: u64
    1u64,                        // step
    1u64,                        // min
    120u64,                      // max
    |new_val| Message::SetWorkMins(new_val),
)
```

### Rendering

Horizontal: `[- button] [centered label] [+ button]` Vertical: `[+ button]` /
`[centered label]` / `[- button]`

The buttons are icon buttons using `list-add-symbolic` and
`list-remove-symbolic`. When at min/max, the respective button is disabled (no
`on_press`).

## Settings Widgets

Used to build settings panels with consistent COSMIC styling.

### `settings::section()`

A titled group of settings items. Renders as a heading + `ListColumn`.

**Source:** `libcosmic/src/widget/settings/section.rs`

```rust
widget::settings::section()
    .title("Section Title")       // optional heading text
    .add(item_element)            // add a child row
    .add(another_item)
    .add_maybe(optional_item)     // add if Some
    .into()                       // -> Element<Message>
```

Note: `view_section("title")` is deprecated. Use `section().title("title")`.

### `settings::item()`

A label-widget pair in a horizontal row.

**Source:** `libcosmic/src/widget/settings/item.rs`

```rust
// Simple: title on left, widget on right
widget::settings::item(
    "Label text",                 // title: impl Into<Cow<str>>
    some_widget,                  // widget: impl Into<Element<Message>>
) -> Row<Message>

// With description (subtitle):
widget::settings::item::builder("Label text")
    .description("Subtitle text")
    .control(some_widget)         // -> Row<Message>

// With toggler shorthand:
widget::settings::item::builder("Label text")
    .toggler(is_checked, |val| Message::Toggle(val))

// Flex variant (responsive layout):
widget::settings::flex_item("Label", widget) -> FlexRow<Message>
```

### `settings::view_column()`

A column with settings-panel spacing for wrapping multiple sections:

```rust
widget::settings::view_column(vec![
    section_1.into(),
    section_2.into(),
])
```

### Composed Example

```rust
fn settings_section(&self) -> Element<'_, Message> {
    widget::settings::section()
        .title(fl!("settings"))
        .add(widget::settings::item(
            fl!("work-mins"),
            widget::spin_button(
                format!("{}", self.work_mins),
                fl!("work-mins"),
                self.work_mins, 1u64, 1u64, 120u64,
                |v| Message::SetWorkMins(v),
            ),
        ))
        .add(widget::settings::item::builder(fl!("notifications"))
            .description(fl!("notifications-desc"))
            .toggler(self.notifications_enabled, |v| Message::SetNotifications(v)))
        .into()
}
```

## Text Widgets

```rust
widget::text::body("Normal text")       // body-sized
widget::text::title1("Large title")     // largest heading
widget::text::heading("Section heading")
widget::text::caption("Small caption")
```

For the panel bar, use the applet helper for proper theming:

```rust
self.core.applet.text("display text").size(14.0)
```

See [applet-lifecycle.md > Panel Bar Activation Button](applet-lifecycle.md) for
how to wrap this in a clickable `text_button` with correct centering.

## Button Widgets

```rust
widget::button::standard("Label").on_press(Message::Click)
widget::button::icon(icon_element).on_press(Message::Click)
```

## Layout Widgets

```rust
widget::row::with_capacity(n)           // horizontal layout
    .push(child)
    .spacing(8)
    .align_y(Alignment::Center)

widget::column::with_capacity(n)        // vertical layout
    .push(child)
    .spacing(12)
    .padding(16)
    .align_x(Alignment::Center)

widget::mouse_area(child)               // clickable wrapper
    .on_press(Message::Click)

widget::container(child)                // single-child wrapper
    .center_x(Length::Fill)
    .center_y(Length::Fill)

widget::horizontal_space()              // flex spacer
```

## Autosize

Measures content and communicates size to the panel, enabling dynamic resizing.
Primary use case: panel buttons with text that changes at runtime.

**Source:** `libcosmic/src/widget/autosize.rs`

```rust
use cosmic::widget;
use cosmic::widget::autosize;
use std::sync::LazyLock;

static AUTOSIZE_ID: LazyLock<widget::Id> =
    LazyLock::new(|| widget::Id::new("autosize-my-widget"));

autosize::autosize(content, AUTOSIZE_ID.clone())
    .limits(limits)   // constrain within suggested_bounds
    .into()
```

The ID must be a stable `LazyLock<widget::Id>` (note: `cosmic::widget::Id`, not
`cosmic::iced::window::Id`) — creating a new ID each render defeats the
measurement caching. Use `.limits(limits)` built from
`self.core.applet.suggested_bounds` to respect panel-imposed constraints.

See [applet-lifecycle.md > Dynamic panel button sizing](applet-lifecycle.md) for
full usage pattern.

## Scrollable

Wraps content in a scrollable viewport. Use when content may exceed available
height (e.g. settings pages in popups).

**Source:** `libcosmic/src/widget/scrollable/scrollable.rs`

```rust
// Vertical scroll (default, most common)
widget::scrollable(child)

// Explicit vertical
widget::scrollable::vertical(child)

// Horizontal
widget::scrollable::horizontal(child)
```

All constructors apply COSMIC-standard scroller dimensions (width=8, padding=8).

### Pattern for scrollable settings pages

Wrap your content column in `scrollable(...)` with `.width(Length::Fill)`:

```rust
let content = widget::column::with_capacity(2)
    .push(header)
    .push(sections)
    .spacing(12)
    .padding(16)
    .align_x(Alignment::Center);

widget::scrollable(content)
    .width(Length::Fill)
    .into()
```

The `popup_container` wrapping happens outside the scrollable — the scroll
region is the inner content only.

## Popup Container

Always wrap popup content with:

```rust
self.core.applet.popup_container(content).into()
```

This applies proper popup styling (background, border, shadow).

## References

- [libcosmic widget module](https://pop-os.github.io/libcosmic/cosmic/widget/index.html)
- [libcosmic demo example](https://github.com/pop-os/libcosmic/blob/master/examples/cosmic/src/window/demo.rs)
  (comprehensive widget showcase)
- [libcosmic applet example](https://github.com/pop-os/libcosmic/tree/master/examples/applet)
