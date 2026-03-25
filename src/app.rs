// SPDX-License-Identifier: GPL-3.0-only

use crate::config::Config;
use crate::fl;
use crate::sound::SoundEvent;
use cosmic::cosmic_config;
use cosmic::cosmic_config::CosmicConfigEntry;
use cosmic::iced::Length;
use cosmic::iced::Limits;
use cosmic::iced::Subscription;
use cosmic::iced::futures::SinkExt;
use cosmic::iced::window::Id;
use cosmic::iced_winit::commands::popup::destroy_popup;
use cosmic::iced_winit::commands::popup::get_popup;
use cosmic::prelude::*;
use cosmic::widget;
use cosmic::widget::autosize;
use std::sync::LazyLock;
use std::time::Duration;

use ConfigField as F;

static AUTOSIZE_MAIN_ID: LazyLock<widget::Id> = LazyLock::new(|| widget::Id::new("autosize-pomo"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PopupPage {
    #[default]
    Main,
    Settings,
}

#[derive(Debug, Clone)]
pub(crate) enum ConfigField {
    WorkMins(u64),
    ShortBreakMins(u64),
    LongBreakMins(u64),
    Sessions(u32),
    SoundWorkComplete(bool),
    SoundShortBreakComplete(bool),
    SoundLongBreakComplete(bool),
    SoundWorkStart(bool),
    SoundPause(bool),
    SoundResume(bool),
    SoundVolume(u8),
    AutoStartWork(bool),
}

pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    popup_page: PopupPage,
    config: Config,
    config_handle: Option<cosmic_config::Config>,
    phase: Phase,
    /// Completed work sessions in the current cycle (0..sessions_before_long_break)
    session_count: u32,
    /// Seconds remaining in the current phase
    remaining_secs: u64,
    /// Whether the timer is actively counting down
    running: bool,
}

impl Default for AppModel {
    fn default() -> Self {
        let config = Config::default();
        let remaining = config.work_duration_secs;
        Self {
            core: cosmic::Core::default(),
            popup: None,
            popup_page: PopupPage::default(),
            config,
            config_handle: None,
            phase: Phase::Work,
            session_count: 0,
            remaining_secs: remaining,
            running: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    UpdateConfig(Config),
    TogglePlayPause,
    ResetTimer,
    ResetAll,
    SetConfig(ConfigField),
    NavigateTo(PopupPage),
    OpenSoundsDir,
    ResetTimingDefaults,
    ResetSoundDefaults,
    Tick,
    Noop,
}

impl AppModel {
    fn phase_duration(&self) -> u64 {
        match self.phase {
            Phase::Work => self.config.work_duration_secs,
            Phase::ShortBreak => self.config.short_break_secs,
            Phase::LongBreak => self.config.long_break_secs,
        }
    }

    fn phase_label(&self) -> String {
        match self.phase {
            Phase::Work => fl!("work"),
            Phase::ShortBreak => fl!("short-break"),
            Phase::LongBreak => fl!("long-break"),
        }
    }

    fn is_idle(&self) -> bool {
        !self.running
            && self.phase == Phase::Work
            && self.session_count == 0
            && self.remaining_secs == self.phase_duration()
    }

    fn time_display(&self) -> String {
        format!(
            "{:02}:{:02}",
            self.remaining_secs / 60,
            self.remaining_secs % 60
        )
    }

    fn format_time(&self) -> String {
        if self.is_idle() {
            "--:--".to_string()
        } else {
            self.time_display()
        }
    }

    fn panel_text(&self) -> String {
        let time = self.time_display();

        let phase = match self.phase {
            Phase::Work => {
                let session = self.session_count + 1;
                let total = self.config.sessions_before_long_break;
                format!("{}{session}/{total}", fl!("panel-work"))
            }
            Phase::ShortBreak => fl!("panel-short-break"),
            Phase::LongBreak => fl!("panel-long-break"),
        };

        let is_paused = !self.running && self.remaining_secs != self.phase_duration();
        if is_paused {
            format!("\u{2016} {phase} {time}")
        } else {
            format!("{phase} {time}")
        }
    }

    fn settings_page(&self) -> Element<'_, Message> {
        let back_btn = widget::button::icon(widget::icon::from_name("go-previous-symbolic"))
            .on_press(Message::NavigateTo(PopupPage::Main));

        let header = widget::row::with_capacity(2)
            .push(back_btn)
            .push(widget::text::heading(fl!("settings")))
            .spacing(8)
            .align_y(cosmic::iced::Alignment::Center);

        let work_mins = self.config.work_duration_secs / 60;
        let short_mins = self.config.short_break_secs / 60;
        let long_mins = self.config.long_break_secs / 60;
        let sessions = self.config.sessions_before_long_break;

        let timing_section = widget::settings::section()
            .title(fl!("phase-timing"))
            .add(widget::settings::item(
                fl!("work-mins"),
                widget::spin_button(
                    format!("{work_mins}"),
                    fl!("work-mins"),
                    work_mins,
                    1u64,
                    1u64,
                    120u64,
                    |v| Message::SetConfig(F::WorkMins(v)),
                ),
            ))
            .add(widget::settings::item(
                fl!("short-break-mins"),
                widget::spin_button(
                    format!("{short_mins}"),
                    fl!("short-break-mins"),
                    short_mins,
                    1u64,
                    1u64,
                    60u64,
                    |v| Message::SetConfig(F::ShortBreakMins(v)),
                ),
            ))
            .add(widget::settings::item(
                fl!("long-break-mins"),
                widget::spin_button(
                    format!("{long_mins}"),
                    fl!("long-break-mins"),
                    long_mins,
                    1u64,
                    1u64,
                    120u64,
                    |v| Message::SetConfig(F::LongBreakMins(v)),
                ),
            ))
            .add(widget::settings::item(
                fl!("sessions-label"),
                widget::spin_button(
                    format!("{sessions}"),
                    fl!("sessions-label"),
                    sessions,
                    1u32,
                    1u32,
                    20u32,
                    |v| Message::SetConfig(F::Sessions(v)),
                ),
            ));

        let behavior_section = widget::settings::section()
            .title(fl!("behavior-settings"))
            .add(
                widget::settings::item::builder(fl!("auto-start-work"))
                    .toggler(self.config.auto_start_work, |v| {
                        Message::SetConfig(F::AutoStartWork(v))
                    }),
            );

        let volume_control = widget::row::with_capacity(2)
            .push(
                widget::slider(5u8..=100, self.config.sound_volume, |v| {
                    Message::SetConfig(F::SoundVolume(v))
                })
                .step(5u8)
                .width(Length::Fill),
            )
            .push(widget::text::body(format!("{}%", self.config.sound_volume)))
            .align_y(cosmic::iced::Alignment::Center)
            .spacing(8)
            .width(Length::Fill);

        let sound_section = widget::settings::section()
            .title(fl!("sound-settings"))
            .add(widget::settings::item::builder(fl!("sound-volume")).control(volume_control))
            .add(
                widget::settings::item::builder(fl!("sound-work-complete"))
                    .toggler(self.config.sound_work_complete, |v| {
                        Message::SetConfig(F::SoundWorkComplete(v))
                    }),
            )
            .add(
                widget::settings::item::builder(fl!("sound-short-break-complete"))
                    .toggler(self.config.sound_short_break_complete, |v| {
                        Message::SetConfig(F::SoundShortBreakComplete(v))
                    }),
            )
            .add(
                widget::settings::item::builder(fl!("sound-long-break-complete"))
                    .toggler(self.config.sound_long_break_complete, |v| {
                        Message::SetConfig(F::SoundLongBreakComplete(v))
                    }),
            )
            .add(
                widget::settings::item::builder(fl!("sound-work-start"))
                    .toggler(self.config.sound_work_start, |v| {
                        Message::SetConfig(F::SoundWorkStart(v))
                    }),
            )
            .add(
                widget::settings::item::builder(fl!("sound-pause"))
                    .toggler(self.config.sound_pause, |v| {
                        Message::SetConfig(F::SoundPause(v))
                    }),
            )
            .add(
                widget::settings::item::builder(fl!("sound-resume"))
                    .toggler(self.config.sound_resume, |v| {
                        Message::SetConfig(F::SoundResume(v))
                    }),
            );

        let reset_timing_btn = widget::button::standard(fl!("reset-timing-defaults"))
            .on_press(Message::ResetTimingDefaults);

        let reset_sound_btn = widget::button::standard(fl!("reset-sound-defaults"))
            .on_press(Message::ResetSoundDefaults);

        let open_dir_btn =
            widget::button::standard(fl!("open-sounds-dir")).on_press(Message::OpenSoundsDir);

        let sound_buttons_row = widget::row::with_capacity(3)
            .push(reset_sound_btn)
            .push(widget::horizontal_space())
            .push(open_dir_btn);

        let sections = widget::settings::view_column(vec![
            timing_section.into(),
            reset_timing_btn.into(),
            behavior_section.into(),
            sound_section.into(),
            sound_buttons_row.into(),
        ]);

        let content = widget::column::with_capacity(2)
            .push(header)
            .push(sections)
            .spacing(12)
            .padding(16)
            .align_x(cosmic::iced::Alignment::Center);

        widget::container(widget::scrollable(content).width(Length::Fill))
            .max_height(400.0)
            .into()
    }

    fn send_notification(&self, body: &str, event: SoundEvent) -> Task<cosmic::Action<Message>> {
        let body = body.to_string();
        let config = self.config.clone();
        Task::perform(
            async move {
                let notify = tokio::task::spawn_blocking(move || {
                    let _ = notify_rust::Notification::new()
                        .summary("Pomo")
                        .body(&body)
                        .show();
                });
                let sound = tokio::task::spawn_blocking(move || {
                    crate::sound::play_sound(event, &config);
                });
                let _ = tokio::join!(notify, sound);
            },
            |_| cosmic::Action::App(Message::Noop),
        )
    }

    fn play_sound_only(&self, event: SoundEvent) -> Task<cosmic::Action<Message>> {
        let config = self.config.clone();
        Task::perform(
            async move {
                let _ = tokio::task::spawn_blocking(move || {
                    crate::sound::play_sound(event, &config);
                })
                .await;
            },
            |_| cosmic::Action::App(Message::Noop),
        )
    }
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = crate::APP_ID;

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let config_handle = cosmic_config::Config::new(Self::APP_ID, Config::VERSION).ok();
        let config = config_handle
            .as_ref()
            .map(|handle| match Config::get_entry(handle) {
                Ok(config) => config,
                Err((_errors, config)) => config,
            })
            .unwrap_or_default();

        let remaining = config.work_duration_secs;
        let app = AppModel {
            core,
            config,
            config_handle,
            remaining_secs: remaining,
            ..Default::default()
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let content: Element<'_, Self::Message> = if self.is_idle() {
            widget::icon::from_name(crate::APP_ID).size(18).into()
        } else {
            self.core.applet.text(self.panel_text()).into()
        };

        let button = widget::button::custom(content)
            .on_press_down(Message::TogglePopup)
            .padding([0, self.core.applet.suggested_padding(true).0])
            .class(cosmic::theme::Button::AppletIcon);

        autosize::autosize(button, AUTOSIZE_MAIN_ID.clone()).into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let content = match self.popup_page {
            PopupPage::Main => {
                let total_sessions = self.config.sessions_before_long_break;
                let session_display = format!("{}/{}", self.session_count + 1, total_sessions);

                let gear_btn =
                    widget::button::icon(widget::icon::from_name("emblem-system-symbolic"))
                        .on_press(Message::NavigateTo(PopupPage::Settings));

                let phase_row = widget::row::with_capacity(4)
                    .push(widget::text::body(self.phase_label()))
                    .push(widget::text::body(session_display))
                    .push(widget::horizontal_space())
                    .push(gear_btn)
                    .spacing(8)
                    .align_y(cosmic::iced::Alignment::Center);

                let countdown = widget::text::title1(self.format_time())
                    .width(Length::Fill)
                    .center();

                let play_pause_label = if self.running {
                    fl!("pause")
                } else {
                    fl!("start")
                };

                let play_pause_btn =
                    widget::button::standard(play_pause_label).on_press(Message::TogglePlayPause);

                let reset_btn =
                    widget::button::standard(fl!("reset")).on_press(Message::ResetTimer);

                let controls_row = widget::row::with_capacity(2)
                    .push(play_pause_btn)
                    .push(reset_btn)
                    .spacing(8)
                    .align_y(cosmic::iced::Alignment::Center);

                let reset_all_btn =
                    widget::button::standard(fl!("reset-all")).on_press(Message::ResetAll);

                widget::column::with_capacity(4)
                    .push(phase_row)
                    .push(countdown)
                    .push(controls_row)
                    .push(reset_all_btn)
                    .spacing(12)
                    .padding(16)
                    .align_x(cosmic::iced::Alignment::Center)
                    .into()
            }
            PopupPage::Settings => self.settings_page(),
        };

        self.core.applet.popup_container(content).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let mut subs = vec![
            self.core()
                .watch_config::<Config>(Self::APP_ID)
                .map(|update| Message::UpdateConfig(update.config)),
        ];

        subs.push(Subscription::run_with_id(
            "pomo-tick",
            cosmic::iced::stream::channel(1, |mut output| async move {
                let mut interval = tokio::time::interval(Duration::from_secs(1));
                loop {
                    interval.tick().await;
                    let _ = output.send(Message::Tick).await;
                }
            }),
        ));

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::Noop => {}

            Message::UpdateConfig(config) => {
                self.config = config;
            }

            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    popup_settings.positioner.size_limits = Limits::NONE
                        .max_width(372.0)
                        .min_width(300.0)
                        .min_height(200.0)
                        .max_height(1080.0);
                    get_popup(popup_settings)
                };
            }

            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                    self.popup_page = PopupPage::Main;
                }
            }

            Message::TogglePlayPause => {
                self.running = !self.running;
                let event = if self.running {
                    if self.phase == Phase::Work && self.remaining_secs == self.phase_duration() {
                        SoundEvent::WorkStart
                    } else {
                        SoundEvent::Resume
                    }
                } else {
                    SoundEvent::Pause
                };
                return self.play_sound_only(event);
            }

            Message::ResetTimer => {
                self.running = false;
                self.remaining_secs = self.phase_duration();
            }

            Message::ResetAll => {
                self.phase = Phase::Work;
                self.session_count = 0;
                self.remaining_secs = self.config.work_duration_secs;
                self.running = false;
            }

            Message::NavigateTo(page) => {
                self.popup_page = page;
            }

            Message::ResetTimingDefaults => {
                let defaults = Config::default();
                if let Some(h) = &self.config_handle {
                    let _ = self
                        .config
                        .set_work_duration_secs(h, defaults.work_duration_secs);
                    let _ = self
                        .config
                        .set_short_break_secs(h, defaults.short_break_secs);
                    let _ = self.config.set_long_break_secs(h, defaults.long_break_secs);
                    let _ = self
                        .config
                        .set_sessions_before_long_break(h, defaults.sessions_before_long_break);
                    let _ = self.config.set_auto_start_work(h, defaults.auto_start_work);
                } else {
                    self.config.work_duration_secs = defaults.work_duration_secs;
                    self.config.short_break_secs = defaults.short_break_secs;
                    self.config.long_break_secs = defaults.long_break_secs;
                    self.config.sessions_before_long_break = defaults.sessions_before_long_break;
                    self.config.auto_start_work = defaults.auto_start_work;
                }
                self.running = false;
                self.phase = Phase::Work;
                self.session_count = 0;
                self.remaining_secs = self.config.work_duration_secs;
            }

            Message::ResetSoundDefaults => {
                let defaults = Config::default();
                if let Some(h) = &self.config_handle {
                    let _ = self
                        .config
                        .set_sound_work_complete(h, defaults.sound_work_complete);
                    let _ = self
                        .config
                        .set_sound_short_break_complete(h, defaults.sound_short_break_complete);
                    let _ = self
                        .config
                        .set_sound_long_break_complete(h, defaults.sound_long_break_complete);
                    let _ = self
                        .config
                        .set_sound_work_start(h, defaults.sound_work_start);
                    let _ = self.config.set_sound_pause(h, defaults.sound_pause);
                    let _ = self.config.set_sound_resume(h, defaults.sound_resume);
                    let _ = self.config.set_sound_volume(h, defaults.sound_volume);
                } else {
                    self.config.sound_work_complete = defaults.sound_work_complete;
                    self.config.sound_short_break_complete = defaults.sound_short_break_complete;
                    self.config.sound_long_break_complete = defaults.sound_long_break_complete;
                    self.config.sound_work_start = defaults.sound_work_start;
                    self.config.sound_pause = defaults.sound_pause;
                    self.config.sound_resume = defaults.sound_resume;
                    self.config.sound_volume = defaults.sound_volume;
                }
            }

            Message::OpenSoundsDir => {
                return Task::perform(
                    async move {
                        let _ = tokio::task::spawn_blocking(move || {
                            let Some(base) = dirs::data_local_dir() else {
                                return;
                            };
                            let path = base.join(crate::APP_ID).join("sounds");
                            let _ = std::fs::create_dir_all(&path);
                            let _ = open::that(&path);
                        })
                        .await;
                    },
                    |_| cosmic::Action::App(Message::Noop),
                );
            }

            Message::SetConfig(field) => {
                let resets_timer = matches!(
                    field,
                    F::WorkMins(_) | F::ShortBreakMins(_) | F::LongBreakMins(_) | F::Sessions(_)
                );
                match field {
                    F::WorkMins(mins) => {
                        let secs = mins * 60;
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_work_duration_secs(h, secs);
                        } else {
                            self.config.work_duration_secs = secs;
                        }
                    }
                    F::ShortBreakMins(mins) => {
                        let secs = mins * 60;
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_short_break_secs(h, secs);
                        } else {
                            self.config.short_break_secs = secs;
                        }
                    }
                    F::LongBreakMins(mins) => {
                        let secs = mins * 60;
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_long_break_secs(h, secs);
                        } else {
                            self.config.long_break_secs = secs;
                        }
                    }
                    F::Sessions(count) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sessions_before_long_break(h, count);
                        } else {
                            self.config.sessions_before_long_break = count;
                        }
                    }
                    F::SoundWorkComplete(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sound_work_complete(h, v);
                        } else {
                            self.config.sound_work_complete = v;
                        }
                    }
                    F::SoundShortBreakComplete(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sound_short_break_complete(h, v);
                        } else {
                            self.config.sound_short_break_complete = v;
                        }
                    }
                    F::SoundLongBreakComplete(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sound_long_break_complete(h, v);
                        } else {
                            self.config.sound_long_break_complete = v;
                        }
                    }
                    F::SoundWorkStart(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sound_work_start(h, v);
                        } else {
                            self.config.sound_work_start = v;
                        }
                    }
                    F::SoundPause(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sound_pause(h, v);
                        } else {
                            self.config.sound_pause = v;
                        }
                    }
                    F::SoundResume(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sound_resume(h, v);
                        } else {
                            self.config.sound_resume = v;
                        }
                    }
                    F::SoundVolume(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_sound_volume(h, v);
                        } else {
                            self.config.sound_volume = v;
                        }
                    }
                    F::AutoStartWork(v) => {
                        if let Some(h) = &self.config_handle {
                            let _ = self.config.set_auto_start_work(h, v);
                        } else {
                            self.config.auto_start_work = v;
                        }
                    }
                }
                if resets_timer {
                    self.running = false;
                    self.phase = Phase::Work;
                    self.session_count = 0;
                    self.remaining_secs = self.config.work_duration_secs;
                }
            }

            Message::Tick => {
                if !self.running {
                    return Task::none();
                }

                if self.remaining_secs > 0 {
                    self.remaining_secs -= 1;
                }

                if self.remaining_secs == 0 {
                    self.running = false;

                    match self.phase {
                        Phase::Work => {
                            self.session_count += 1;

                            let notification_body = fl!("work-complete");

                            if self
                                .session_count
                                .is_multiple_of(self.config.sessions_before_long_break)
                            {
                                self.phase = Phase::LongBreak;
                                self.session_count = 0;
                            } else {
                                self.phase = Phase::ShortBreak;
                            }

                            self.remaining_secs = self.phase_duration();
                            self.running = true; // auto-start breaks

                            return self
                                .send_notification(&notification_body, SoundEvent::WorkComplete);
                        }
                        Phase::ShortBreak => {
                            let notification_body = fl!("break-complete");
                            self.phase = Phase::Work;
                            self.remaining_secs = self.phase_duration();
                            if self.config.auto_start_work {
                                self.running = true;
                            }

                            return self.send_notification(
                                &notification_body,
                                SoundEvent::ShortBreakComplete,
                            );
                        }
                        Phase::LongBreak => {
                            let notification_body = fl!("break-complete");
                            self.phase = Phase::Work;
                            self.remaining_secs = self.phase_duration();

                            return self.send_notification(
                                &notification_body,
                                SoundEvent::LongBreakComplete,
                            );
                        }
                    }
                }
            }
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced_runtime::Appearance> {
        Some(cosmic::applet::style())
    }
}
