# COSMIC Panel Applet Lifecycle

> **Crate:** `libcosmic v1.0.0` (git rev `384e8f6e`) **Key source files:**
>
> - `libcosmic/src/app/mod.rs` - `Application` trait
> - `libcosmic/src/applet/mod.rs` - applet runner and popup helpers
> - `libcosmic/src/core.rs` - `Core` struct, `watch_config`

## Architecture: The Elm Architecture (TEA)

COSMIC apps follow TEA (Model-View-Update):

```
State (AppModel) --> view() --> Element tree --> rendered UI
                                                    |
                                                user action
                                                    |
                                                 Message
                                                    |
                                update(message) --> new State --> view() --> ...
```

Side effects are returned as `Task<cosmic::Action<Message>>` from `update()`.

## The `cosmic::Application` Trait

```rust
impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;  // tokio or smol
    type Flags = ();                             // passed to init()
    type Message = Message;                      // your message enum

    const APP_ID: &'static str = "com.example.MyApplet";

    fn core(&self) -> &cosmic::Core { &self.core }
    fn core_mut(&mut self) -> &mut cosmic::Core { &mut self.core }

    // Called once at startup
    fn init(core: cosmic::Core, flags: Self::Flags)
        -> (Self, Task<cosmic::Action<Self::Message>>);

    // Panel bar view (always visible in the panel)
    fn view(&self) -> Element<'_, Self::Message>;

    // Popup window view (shown when popup is open)
    fn view_window(&self, id: Id) -> Element<'_, Self::Message>;

    // Handle messages, return side effects
    fn update(&mut self, message: Self::Message)
        -> Task<cosmic::Action<Self::Message>>;

    // Reactive subscriptions (timers, config watchers, etc.)
    fn subscription(&self) -> Subscription<Self::Message>;

    // Called when a window close is requested
    fn on_close_requested(&self, id: Id) -> Option<Message>;

    // Applet styling
    fn style(&self) -> Option<cosmic::iced_runtime::Appearance> {
        Some(cosmic::applet::style())
    }
}
```

## Entry Point

```rust
fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<AppModel>(())
}
```

The `()` argument is the `Flags` type passed to `init()`.

## Core Struct

`cosmic::Core` is injected into `init()` and must be stored in your model. It
provides:

- `self.core.applet.text(s)` - themed text for the panel bar
- `self.core.applet.popup_container(content)` - wraps popup content with proper
  styling
- `self.core.applet.get_popup_settings(...)` - creates popup window
  configuration
- `self.core.main_window_id()` - the panel bar window ID
- `self.core().watch_config::<T>(app_id)` - config change subscription

## Panel Bar Activation Button

The `view()` method returns the widget shown in the panel bar. Use `text_button`
for a clickable text element with proper hover styling (rounded highlight
background).

```rust
fn view(&self) -> Element<'_, Self::Message> {
    let text = self.core.applet.text("12:34").size(14.0)
        .width(Length::Fill)
        .align_x(cosmic::iced::Alignment::Center);

    self.core
        .applet
        .text_button(text, Message::TogglePopup)
        .into()
}
```

### Gotcha: horizontal centering

`text_button` only centers content **vertically** (`align_y(Center)` +
`height(Fill)`). It does **not** horizontally center. Without
`.width(Length::Fill).align_x(Alignment::Center)` on the text, the label will be
left-aligned within the hover area.

### Dynamic panel button sizing with autosize

`text_button()` doesn't communicate content size changes to the panel. When
button text changes dynamically (e.g. a timer switching from "--:--" to
"00:58"), the panel doesn't know to resize, causing clipping and artifacts.

For dynamic content, wrap the button in `autosize::autosize()` instead of using
`text_button()`. This measures content and tells the panel how much space is
needed.

```rust
use cosmic::widget;
use cosmic::widget::autosize;
use std::sync::LazyLock;

static AUTOSIZE_MAIN_ID: LazyLock<widget::Id> =
    LazyLock::new(|| widget::Id::new("autosize-my-applet"));

fn view(&self) -> Element<'_, Self::Message> {
    let text = self.core.applet.text("12:34").size(14.0)
        .align_x(cosmic::iced::Alignment::Center);

    let button = widget::button::custom(text)
        .on_press_down(Message::TogglePopup)
        .padding([0, self.core.applet.suggested_padding(true).1 + 10])
        .class(cosmic::theme::Button::AppletIcon);

    let mut limits = Limits::NONE.min_width(1.).min_height(1.);
    if let Some(b) = self.core.applet.suggested_bounds {
        if b.width > 0.0 {
            limits = limits.max_width(b.width);
        }
        if b.height > 0.0 {
            limits = limits.max_height(b.height);
        }
    }

    autosize::autosize(button, AUTOSIZE_MAIN_ID.clone())
        .limits(limits)
        .into()
}
```

Key points:

- Use `widget::button::custom()` with `Button::AppletIcon` class — same styling
  as `text_button()`, but you control the wrapper
- The `LazyLock<widget::Id>` must be stable across renders (static, not created
  each call). Note: this is `cosmic::widget::Id`, not `cosmic::iced::window::Id`
- Read `self.core.applet.suggested_bounds` for panel-imposed size limits
- Do **not** set `.width(Length::Fill)` on the text — let autosize measure
  natural width

Reference: minimon-applet uses this pattern for dynamic panel content.

**Gotcha: sub-pixel text clipping with autosize**

`autosize` measures content as `f32` but the Wayland compositor truncates
fractional logical pixels to integers when sizing the panel slot. This can clip
the rightmost glyph by a few sub-pixels. Add 10 extra pixel to horizontal button
padding to compensate:

```rust
.padding([0, self.core.applet.suggested_padding(true).1 + 10])
```

### Other button helpers

- `self.core.applet.icon_button(icon_name)` — icon-only panel button (most stock
  COSMIC applets use this)
- `self.core.applet.text_button(text, message)` — text panel button with hover
  styling

## Popup Windows

Applets show a popup when clicked. The popup is a separate window managed via
messages.

### Opening a popup

```rust
use cosmic::iced::window::Id;
use cosmic::iced::Limits;
use cosmic::iced_winit::commands::popup::get_popup;

Message::TogglePopup => {
    if let Some(p) = self.popup.take() {
        return destroy_popup(p);
    }

    let new_id = Id::unique();
    self.popup.replace(new_id);

    let mut popup_settings = self.core.applet.get_popup_settings(
        self.core.main_window_id().unwrap(),
        new_id,
        None, // width
        None, // height
        None, // anchor
    );

    popup_settings.positioner.size_limits = Limits::NONE
        .max_width(372.0)
        .min_width(300.0)
        .min_height(200.0)
        .max_height(1080.0);

    return get_popup(popup_settings);
}
```

### Closing a popup

```rust
use cosmic::iced_winit::commands::popup::destroy_popup;

Message::PopupClosed(id) => {
    if self.popup.as_ref() == Some(&id) {
        self.popup = None;
    }
}
```

### Handling close requests

```rust
fn on_close_requested(&self, id: Id) -> Option<Message> {
    Some(Message::PopupClosed(id))
}
```

### Rendering the popup

```rust
fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
    let content = widget::column::with_capacity(3)
        .push(/* widgets */)
        .spacing(12)
        .padding(16);

    self.core.applet.popup_container(content).into()
}
```

## Subscriptions

Subscriptions are reactive event sources. They're recalculated whenever state
changes.

```rust
fn subscription(&self) -> Subscription<Self::Message> {
    let mut subs = vec![
        // Config watcher (always active)
        self.core()
            .watch_config::<Config>(Self::APP_ID)
            .map(|update| Message::UpdateConfig(update.config)),
    ];

    // Conditional subscription (only when timer is running)
    if self.running {
        subs.push(
            time::every(Duration::from_secs(1)).map(|_| Message::Tick)
        );
    }

    Subscription::batch(subs)
}
```

Key: subscriptions are added/removed dynamically based on state. When
`self.running` becomes false, the tick subscription is dropped automatically on
the next frame.

## Side Effects via Task

`update()` returns `Task<cosmic::Action<Message>>` for async work:

```rust
Task::perform(
    async move {
        // async work here (notifications, network, etc.)
    },
    |_result| cosmic::Action::App(Message::SomeFollowup),
)
```

For blocking work, spawn a blocking task inside:

```rust
Task::perform(
    async move {
        let _ = tokio::task::spawn_blocking(move || {
            // blocking I/O here
        }).await;
    },
    |_| cosmic::Action::App(Message::Noop),
)
```

For independent blocking tasks that should run concurrently (e.g.,
notification + sound), spawn them separately and join:

```rust
Task::perform(
    async move {
        let notify = tokio::task::spawn_blocking(move || {
            let _ = notify_rust::Notification::new()
                .summary("App")
                .body(&body)
                .show();
        });
        let sound = tokio::task::spawn_blocking(move || {
            play_sound(event, &config);
        });
        let _ = tokio::join!(notify, sound);
    },
    |_| cosmic::Action::App(Message::Noop),
)
```

Return `Task::none()` when no side effect is needed.

## Message Pattern

```rust
#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,              // UI interaction
    PopupClosed(Id),          // window lifecycle
    UpdateConfig(Config),     // external config change
    SetConfig(ConfigField),   // user config edit (write to disk)
    TogglePlayPause,          // domain logic
    Tick,                     // subscription event
    Noop,                     // side-effect completion sentinel
}
```

The `Message` enum must be `pub` (required by `cosmic::Application` trait).

## Localization

Uses `i18n-embed` with Fluent:

```rust
// i18n/en/app_name.ftl
settings = Settings
work-mins = Work (min)

// In code:
fl!("settings")    // -> "Settings"
fl!("work-mins")   // -> "Work (min)"
```

## References

- [libcosmic book: Panel Applets](https://pop-os.github.io/libcosmic-book/panel-applets.html)
- [libcosmic applet example](https://github.com/pop-os/libcosmic/tree/master/examples/applet)
- [cosmic-app-template](https://github.com/pop-os/cosmic-app-template)
