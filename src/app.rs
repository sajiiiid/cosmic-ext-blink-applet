// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use crate::config::Config;
use crate::fl;
use cosmic::Theme;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::futures::SinkExt;
use cosmic::iced::{Alignment, Length, Limits, Subscription, window::Id};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::prelude::*;
use cosmic::widget::{self, container};

const EYE_SVG: &[u8] = include_bytes!("../resources/eye.svg");
const PAUSE_SVG: &[u8] = include_bytes!("../resources/pause.svg");

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Focus,
    Rest,
}

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    config: Config,
    #[allow(dead_code)]
    config_handler: Option<cosmic_config::Config>,
    phase: Phase,
    remaining_secs: u32,
    paused: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    UpdateConfig(Config),
    Tick,
    Start,
    Pause,
    Resume,
    Reset,
    SetFocusMins(u32),
    SetRestSecs(u32),
}

impl AppModel {
    fn start_focus(&mut self) {
        self.phase = Phase::Focus;
        self.remaining_secs = self.config.focus_mins * 60;
        self.paused = false;
    }

    fn reset_timer(&mut self) {
        self.phase = Phase::Idle;
        self.remaining_secs = self.config.focus_mins * 60;
        self.paused = false;
    }

    #[allow(clippy::cast_precision_loss)]
    fn progress(&self) -> f32 {
        match self.phase {
            Phase::Focus => {
                let total = self.config.focus_mins * 60;
                if total > 0 {
                    1.0 - (self.remaining_secs as f32 / total as f32)
                } else {
                    0.0
                }
            }
            Phase::Rest => {
                let total = self.config.rest_secs;
                if total > 0 {
                    1.0 - (self.remaining_secs as f32 / total as f32)
                } else {
                    0.0
                }
            }
            Phase::Idle => 0.0,
        }
    }

    fn controls(&self) -> Element<'_, Message> {
        let controls = match (self.phase, self.paused) {
            (Phase::Idle, _) => {
                widget::Row::new().push(widget::button::suggested(fl!("start")).on_press(Message::Start))
            }
            (_, true) => widget::Row::new()
                .push(widget::button::suggested(fl!("resume")).on_press(Message::Resume))
                .push(widget::button::destructive(fl!("reset")).on_press(Message::Reset)),
            (_, false) => widget::Row::new()
                .push(widget::button::standard(fl!("pause")).on_press(Message::Pause))
                .push(widget::button::destructive(fl!("reset")).on_press(Message::Reset)),
        };

        controls.spacing(8).into()
    }

    fn display_secs(&self) -> u32 {
        match self.phase {
            Phase::Idle => self.config.focus_mins * 60,
            Phase::Focus | Phase::Rest => self.remaining_secs,
        }
    }

    fn format_time(&self) -> String {
        if self.phase == Phase::Rest {
            format!("{}s", self.remaining_secs)
        } else {
            let mins = self.display_secs().div_ceil(60);
            format!("{mins}m")
        }
    }

    fn format_time_full(&self) -> String {
        let secs = self.display_secs();
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    fn phase_color(&self) -> cosmic::iced::Color {
        match self.phase {
            Phase::Focus => cosmic::iced::Color::from_rgb(0.20, 0.60, 0.86), // Blue
            Phase::Rest => cosmic::iced::Color::from_rgb(0.18, 0.80, 0.44),  // Green
            Phase::Idle => cosmic::iced::Color::from_rgba(1.0, 1.0, 1.0, 0.1),
        }
    }

    fn phase_color_muted(&self) -> cosmic::iced::Color {
        let c = self.phase_color();
        cosmic::iced::Color::from_rgba(c.r, c.g, c.b, 0.3)
    }

    fn update_config_value(&mut self, value: u32, update: impl FnOnce(&mut Config, u32)) {
        update(&mut self.config, value);
        self.save_config();
    }

    fn save_config(&self) {
        if let Some(ref handler) = self.config_handler {
            let _ = self.config.write_entry(handler);
        }
    }

    fn settings_section(&self) -> Element<'_, Message> {
        widget::Column::new()
            .push(setting_row(
                fl!("focus-mins"),
                self.config.focus_mins,
                1,
                120,
                Message::SetFocusMins,
            ))
            .push(setting_row(
                fl!("rest-secs"),
                self.config.rest_secs,
                5,
                300,
                Message::SetRestSecs,
            ))
            .spacing(8)
            .into()
    }
}

fn colored_bg(color: cosmic::iced::Color, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(color.into()),
        border: cosmic::iced::Border {
            radius: radius.into(),
            ..Default::default()
        },
        ..container::Style::default()
    }
}

fn setting_row<'a>(
    label: String,
    value: u32,
    min: u32,
    max: u32,
    on_change: fn(u32) -> Message,
) -> Element<'a, Message> {
    widget::Row::new()
        .push(widget::text(label).width(Length::Fill))
        .push(widget::spin_button(
            format!("{value}"),
            format!("{value}"),
            value,
            1,
            min,
            max,
            on_change,
        ))
        .align_y(Alignment::Center)
        .spacing(8)
        .into()
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "com.github.sajiiiid.CosmicExtBlinkApplet";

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
        let (config, config_handler) =
            match cosmic_config::Config::new(Self::APP_ID, Config::VERSION) {
                Ok(handler) => {
                    let config = match Config::get_entry(&handler) {
                        Ok(config) => config,
                        Err((_errors, config)) => config,
                    };
                    (config, Some(handler))
                }
                Err(_) => (Config::default(), None),
            };

        let app = AppModel {
            core,
            config,
            config_handler,
            ..Default::default()
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let (_, panel_h) = self.core.applet.suggested_window_size();
        #[allow(clippy::cast_precision_loss)]
        let diameter = panel_h.get() as f32;
        let radius = diameter / 2.0;

        let icon_bytes = if self.paused { PAUSE_SVG } else { EYE_SVG };
        let icon = widget::icon(widget::icon::from_svg_bytes(icon_bytes).symbolic(true))
            .width(Length::Fixed(18.0))
            .height(Length::Fixed(18.0));

        let active = self.phase != Phase::Idle;
        let bg_color = if active {
            self.phase_color_muted()
        } else {
            cosmic::iced::Color::TRANSPARENT
        };

        let mut row = widget::Row::new().push(icon).align_y(Alignment::Center);
        if active {
            row = row
                .push(widget::text(self.format_time()).size(14.0))
                .spacing(4);
        }

        let pill_height = diameter * 0.8;
        let pill_radius = pill_height / 2.0;
        let content = widget::container(row)
            .height(Length::Fixed(if active { pill_height } else { diameter }))
            .width(if active {
                Length::Shrink
            } else {
                Length::Fixed(diameter)
            })
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .padding(if active {
                [0.0, pill_radius / 2.0]
            } else {
                [0.0, 0.0]
            })
            .style(move |_theme: &Theme| {
                let r = if active { pill_radius } else { radius };
                container::Style {
                    background: Some(bg_color.into()),
                    border: cosmic::iced::Border {
                        radius: r.into(),
                        ..Default::default()
                    },
                    ..container::Style::default()
                }
            });

        // Left click is bound strictly to toggle the UI popup. 
        // Right click is left completely unbound so the desktop panel ignores it.
        widget::button::custom(self.core.applet.autosize_window(content))
            .on_press(Message::TogglePopup)
            .class(cosmic::theme::Button::AppletIcon)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let phase_text = match self.phase {
            Phase::Idle => fl!("idle"),
            Phase::Focus => fl!("focus"),
            Phase::Rest => fl!("rest"),
        };

        let timer_text = self.format_time_full();
        let progress = self.progress();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let bar_width = (280.0 * progress) as u16;

        let progress_bar = widget::container(
            widget::container(widget::space())
                .width(Length::Fixed(f32::from(bar_width)))
                .height(6)
                .style(colored_bg(self.phase_color(), 4.0)),
        )
        .width(280)
        .height(6)
        .style(colored_bg(
            cosmic::iced::Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            4.0,
        ));

        // Timer display with colored background
        let timer_block = widget::container(
            widget::Column::new()
                .push(widget::text(phase_text).size(16))
                .push(widget::text(timer_text).size(36))
                .spacing(6)
                .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([20, 24])
        .align_x(Alignment::Center)
        .style(colored_bg(self.phase_color_muted(), 12.0));

        let content = widget::Column::new()
            .push(timer_block)
            .push(progress_bar)
            .push(self.controls())
            .push(widget::divider::horizontal::default())
            .push(self.settings_section())
            .spacing(16)
            .align_x(Alignment::Center)
            .padding(16);

        self.core.applet.popup_container(content).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let mut subs = vec![
            self.core()
                .watch_config::<Config>(Self::APP_ID)
                .map(|update| Message::UpdateConfig(update.config)),
        ];

        if self.phase != Phase::Idle && !self.paused {
            struct TimerTick;
            subs.push(Subscription::run_with(
                std::any::TypeId::of::<TimerTick>(),
                |_| {
                    cosmic::iced::stream::channel::<Message>(1, async |mut channel| {
                        loop {
                            tokio::time::sleep(Duration::from_secs(1)).await;
                            _ = channel.send(Message::Tick).await;
                        }
                    })
                },
            ));
        }

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::Tick => {
                if self.remaining_secs > 0 {
                    self.remaining_secs -= 1;
                } else {
                    match self.phase {
                        Phase::Focus => {
                            let _ = notify_rust::Notification::new()
                                .summary("Rest Your Eyes!")
                                .body("Look at something 20 feet away for 20 seconds.")
                                .appname("cosmic-ext-blink-applet")
                                .icon("com.github.sajiiiid.CosmicExtBlinkApplet")
                                .hint(notify_rust::Hint::SoundName("message-new-instant".to_owned()))
                                .show();

                            std::thread::spawn(|| {
                                if let Ok(mut child) = std::process::Command::new("paplay")
                                    .arg("/usr/share/sounds/freedesktop/stereo/message-new-instant.oga")
                                    .spawn()
                                {
                                    let _ = child.wait();
                                }
                            });

                            self.phase = Phase::Rest;
                            self.remaining_secs = self.config.rest_secs;
                        }
                        Phase::Rest => {
                            let _ = notify_rust::Notification::new()
                                .summary("Focus Time!")
                                .body("Back to focus. Protect your eyes.")
                                .appname("cosmic-ext-blink-applet")
                                .icon("com.github.sajiiiid.CosmicExtBlinkApplet")
                                .hint(notify_rust::Hint::SoundName("message-new-instant".to_owned()))
                                .show();

                            std::thread::spawn(|| {
                                if let Ok(mut child) = std::process::Command::new("paplay")
                                    .arg("/usr/share/sounds/freedesktop/stereo/message-new-instant.oga")
                                    .spawn()
                                {
                                    let _ = child.wait();
                                }
                            });

                            self.phase = Phase::Focus;
                            self.remaining_secs = self.config.focus_mins * 60;
                        }
                        Phase::Idle => {}
                    }
                }
            }
            Message::Start => self.start_focus(),
            Message::Pause => {
                self.paused = true;
            }
            Message::Resume => {
                self.paused = false;
            }
            Message::Reset => self.reset_timer(),
            Message::SetFocusMins(val) => self.update_config_value(val, |config, value| {
                config.focus_mins = value;
            }),
            Message::SetRestSecs(val) => self.update_config_value(val, |config, value| {
                config.rest_secs = value;
            }),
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
                        .min_height(100.0)
                        .max_height(400.0);
                    get_popup(popup_settings)
                };
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
