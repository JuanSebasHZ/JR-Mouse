//! Main window and UI state for the JR Mouse replacement app.

use std::time::{Duration, Instant};

use eframe::egui;

use jrmouse_core::protocol::{self, ButtonAction, LedMode};
use jrmouse_core::settings::{Language, Profile, Settings, Theme};

use crate::connection::{self, Reply, Request};
use crate::i18n::{self, Strings};
use crate::ui::theme::secondary;

/// Physical buttons the vendor application exposes (its `K1..K7` rows map to
/// these indices through `KEYMAP`).
const BUTTONS: &[u8] = &[1, 2, 3, 4, 5, 6, 8];

const TOAST_SECS: f32 = 4.0;

pub struct JrMouseApp {
    pub(crate) settings: Settings,
    saved: Settings,
    connected: bool,
    worker: Option<(
        std::sync::mpsc::Sender<Request>,
        std::sync::mpsc::Receiver<Reply>,
    )>,
    busy: bool,
    close_after_request: bool,
    #[cfg(windows)]
    pub(crate) launch_at_sign_in: Option<bool>,
    log: Vec<String>,
    ini_path: String,
    toast: Option<(String, Instant)>,
    theme_applied: Option<Theme>,
    pub(crate) selected_button: u8,
    pub(crate) selected_page: crate::ui::navigation::Page,
}

impl JrMouseApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let path = Settings::default_path();
        let settings = Settings::load_or_default(&path);
        let saved = settings.clone();

        let mut app = Self {
            settings,
            saved,
            connected: false,
            worker: Some(connection::spawn(cc.egui_ctx.clone())),
            busy: false,
            close_after_request: false,
            #[cfg(windows)]
            launch_at_sign_in: crate::startup::enabled().ok(),
            log: Vec::new(),
            ini_path: default_ini_path(),
            toast: None,
            theme_applied: None,
            selected_button: 1,
            selected_page: crate::ui::navigation::Page::Home,
        };
        app.apply_theme(&cc.egui_ctx);
        if cfg!(debug_assertions) {
            if let Some(page) = std::env::var("JRMOUSE_REVIEW_PAGE")
                .ok()
                .and_then(|page| page.parse::<usize>().ok())
                .and_then(|index| crate::ui::navigation::Page::ALL.get(index).copied())
            {
                app.selected_page = page;
                app.worker = None;
                return app;
            }
        }
        app.refresh();
        app
    }

    // ---------------------------------------------------------------- device

    fn refresh(&mut self) {
        self.request(Request::Connect);
    }

    fn apply(&mut self) {
        if self.connected {
            self.request(Request::Apply(self.settings.active().reports()));
        } else {
            self.toast = Some((self.strings().not_found.into(), Instant::now()));
        }
    }

    fn request(&mut self, request: Request) {
        if !self.busy {
            self.busy = self
                .worker
                .as_ref()
                .is_some_and(|(tx, _)| tx.send(request).is_ok());
            if !self.busy {
                self.toast = Some((self.strings().not_found.into(), Instant::now()));
            }
        }
    }

    fn receive(&mut self) {
        if !self.busy {
            return;
        }
        let Some((_, replies)) = &self.worker else {
            return;
        };
        let reply = match replies.try_recv() {
            Ok(reply) => reply,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Reply {
                connected: false,
                log: Vec::new(),
                applied: Some(false),
            },
        };
        self.busy = false;
        self.connected = reply.connected;
        self.log.extend(reply.log);
        if let Some(applied) = reply.applied {
            let message = if !applied {
                self.text(
                    "No se pudo enviar. Revisa el registro.",
                    "Send failed. Check the log.",
                )
            } else {
                match self.settings.save(&Settings::default_path()) {
                    Ok(()) => {
                        self.saved = self.settings.clone();
                        self.strings().applied
                    }
                    Err(error) => {
                        self.log.push(format!("save failed: {error}"));
                        self.text(
                            "Enviado al ratón; no se pudo guardar.",
                            "Sent to mouse; local save failed.",
                        )
                    }
                }
            };
            self.toast = Some((message.into(), Instant::now()));
        }
    }

    fn cancel(&mut self) {
        self.settings = self.saved.clone();
        self.toast = Some((self.strings().cancel.to_string(), Instant::now()));
    }

    fn import_ini(&mut self) {
        let strings = *i18n::strings(self.settings.language);
        match std::fs::read(&self.ini_path) {
            Ok(bytes) => {
                // The vendor file is GBK-ish; ASCII keys are unaffected.
                let text = String::from_utf8_lossy(&bytes);
                match Profile::from_vendor_ini(&text) {
                    Some(profile) => {
                        let name = self.settings.active().name.clone();
                        let mut profile = profile;
                        profile.name = name;
                        *self.settings.active_mut() = profile;
                        self.log.push(format!("import: {}", self.ini_path));
                        self.toast = Some((strings.import_ok.to_string(), Instant::now()));
                    }
                    None => self.toast = Some((strings.import_failed.to_string(), Instant::now())),
                }
            }
            Err(error) => {
                self.log.push(format!("import failed: {error}"));
                self.toast = Some((strings.import_failed.to_string(), Instant::now()));
            }
        }
    }

    pub(crate) fn strings(&self) -> &'static Strings {
        i18n::strings(self.settings.language)
    }

    pub(crate) fn text(&self, es: &'static str, en: &'static str) -> &'static str {
        i18n::localized(self.settings.language, es, en)
    }

    pub(crate) fn set_preferences(&mut self, language: Language, theme: Theme) {
        if (language, theme) == (self.settings.language, self.settings.theme) {
            return;
        }
        self.settings.language = language;
        self.settings.theme = theme;
        self.saved.language = language;
        self.saved.theme = theme;
        // Preferences are independent of pending edits to profiles.
        if let Err(error) = self.saved.save(&Settings::default_path()) {
            self.log.push(format!("save failed: {error}"));
            self.toast = Some((self.strings().settings_failed.into(), Instant::now()));
        } else {
            self.toast = Some((self.strings().settings_saved.into(), Instant::now()));
        }
    }

    #[cfg(windows)]
    pub(crate) fn set_launch_at_sign_in(&mut self, enabled: bool) {
        match crate::startup::set_enabled(enabled) {
            Ok(()) => {
                self.launch_at_sign_in = Some(enabled);
                self.toast = Some((self.strings().settings_saved.into(), Instant::now()));
            }
            Err(error) => {
                self.log.push(format!("startup: {error}"));
                self.toast = Some((self.strings().settings_failed.into(), Instant::now()));
            }
        }
    }

    #[cfg(windows)]
    pub(crate) fn set_keep_in_tray(&mut self, enabled: bool) {
        let mut saved = self.saved.clone();
        saved.keep_in_tray = enabled;
        match saved.save(&Settings::default_path()) {
            Ok(()) => {
                self.saved = saved;
                self.settings.keep_in_tray = enabled;
                self.toast = Some((self.strings().settings_saved.into(), Instant::now()));
            }
            Err(error) => {
                self.log.push(format!("save failed: {error}"));
                self.toast = Some((self.strings().settings_failed.into(), Instant::now()));
            }
        }
    }

    // ----------------------------------------------------------------- theme

    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.theme_applied == Some(self.settings.theme) {
            return;
        }
        crate::ui::theme::install(ctx, self.settings.theme);
        self.theme_applied = Some(self.settings.theme);
    }

    // ------------------------------------------------------------------- ui

    fn top_bar(&mut self, ctx: &egui::Context) {
        let strings = self.strings();
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                crate::ui::icons::paint(
                    ui.painter(),
                    icon_rect,
                    crate::ui::icons::Icon::Mouse,
                    crate::ui::theme::Palette::current(ui.ctx()).accent,
                );
                ui.label(
                    egui::RichText::new(strings.window_title)
                        .size(22.0)
                        .strong(),
                );
                ui.separator();
                ui.label(secondary(ui, "JR CTMGJR-017 RGB"))
                    .on_hover_text(strings.subtitle);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (dot, text) = if self.connected {
                        (egui::Color32::from_rgb(0x2e, 0xb8, 0x5c), strings.connected)
                    } else {
                        (
                            egui::Color32::from_rgb(0xd0, 0x4b, 0x4b),
                            strings.disconnected,
                        )
                    };
                    let (indicator, _) =
                        ui.allocate_exact_size(egui::vec2(10.0, 12.0), egui::Sense::hover());
                    ui.painter().circle_filled(indicator.center(), 3.5, dot);
                    ui.label(text).on_hover_text(if self.connected {
                        text
                    } else {
                        strings.not_found
                    });
                    if ui
                        .add_enabled(!self.busy, egui::Button::new(strings.refresh))
                        .clicked()
                    {
                        self.refresh();
                    }
                    if ui
                        .add(
                            egui::Label::new(&self.settings.active().name)
                                .truncate()
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_text(strings.profiles)
                        .clicked()
                    {
                        self.selected_page = crate::ui::navigation::Page::Profiles;
                    }
                });
            });
            ui.add_space(6.0);
        });
    }

    fn bottom_bar(&mut self, ctx: &egui::Context) {
        let strings = self.strings();
        egui::TopBottomPanel::bottom("bottom").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let status_width = (ui.available_width() - 278.0).max(0.0);
                let status = if self.busy {
                    self.text("Operación en curso…", "Working…")
                } else {
                    self.toast.as_ref().map_or_else(
                        || {
                            if self.saved != self.settings {
                                self.text("Cambios pendientes", "Unsaved changes")
                            } else {
                                self.text("Sin cambios pendientes", "No unsaved changes")
                            }
                        },
                        |(message, _)| message.as_str(),
                    )
                };
                ui.allocate_ui_with_layout(
                    egui::vec2(status_width, 36.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(status_width);
                        ui.add(egui::Label::new(status).truncate())
                            .on_hover_text(status);
                    },
                );
                if ui
                    .add_enabled(
                        !self.busy,
                        crate::ui::widgets::SecondaryButton::new(strings.cancel),
                    )
                    .clicked()
                {
                    self.cancel();
                }
                if ui
                    .add_enabled(
                        !self.busy,
                        crate::ui::widgets::PrimaryButton::new(strings.apply).min_width(162.0),
                    )
                    .clicked()
                {
                    self.apply();
                }
            });
            ui.add_space(4.0);
        });
    }

    pub(crate) fn profiles(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let active = self.settings.active_profile;
            for index in 0..4 {
                let name = self.settings.profiles[index].name.clone();
                let short_name: String = name.chars().take(23).collect();
                let label = format!(
                    "{:02}  {short_name}{}",
                    index + 1,
                    if short_name != name { "…" } else { "" }
                );
                if ui
                    .selectable_label(active == index, label)
                    .on_hover_text(name)
                    .clicked()
                {
                    self.settings.active_profile = index;
                }
            }
        });
        ui.add_space(4.0);
    }

    pub(crate) fn profile_name(&mut self, ui: &mut egui::Ui) {
        let strings = self.strings();
        let mut name = self.settings.active().name.clone();
        ui.horizontal(|ui| {
            ui.label(strings.rename_hint);
            if ui.text_edit_singleline(&mut name).changed() {
                self.settings.active_mut().name = name;
            }
        });
    }

    pub(crate) fn buttons_section(&mut self, ui: &mut egui::Ui) {
        let strings = self.strings();
        let language = self.settings.language;
        crate::ui::widgets::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(secondary(
                ui,
                format!("{} / {}", strings.button, strings.action),
            ));
            ui.add_space(4.0);
            for &index in BUTTONS {
                ui.horizontal_wrapped(|ui| {
                    let physical = match index {
                        1 => strings.button_left,
                        2 => strings.button_middle,
                        3 => strings.button_right,
                        4 => strings.button_back,
                        5 => strings.button_forward,
                        6 => strings.button_dpi_plus,
                        _ => strings.button_dpi_loop,
                    };
                    if ui
                        .add_sized(
                            [128.0, 36.0],
                            egui::Button::new(format!("K{index} · {physical}"))
                                .selected(index == self.selected_button),
                        )
                        .clicked()
                    {
                        self.selected_button = index;
                    }
                    let profile = self.settings.active_mut();
                    let current = profile
                        .buttons
                        .get(&index)
                        .copied()
                        .or_else(|| Profile::default().buttons.get(&index).copied())
                        .unwrap_or(ButtonAction::Left);
                    let label = i18n::action_label(current, language);

                    let mut selected = current;
                    egui::ComboBox::from_id_salt(("button", index))
                        .selected_text(label)
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            for action in ButtonAction::ALL {
                                ui.selectable_value(
                                    &mut selected,
                                    action,
                                    i18n::action_label(action, language),
                                );
                            }
                        });
                    if selected != current {
                        profile.buttons.insert(index, selected);
                    }
                });
            }
        });
    }

    pub(crate) fn dpi_section(&mut self, ui: &mut egui::Ui) {
        let strings = self.strings();
        crate::ui::widgets::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().slider_width = 180.0;
            ui.label(egui::RichText::new(strings.dpi).strong());
            ui.label(secondary(ui, strings.dpi_hint).small());
            ui.add_space(4.0);
            for stage in 0..4usize {
                let profile = self.settings.active_mut();
                ui.horizontal_wrapped(|ui| {
                    let dpi = profile.dpi[stage].dpi;
                    let mut level = protocol::DPI_LEVELS
                        .iter()
                        .position(|&(_, value)| value == dpi)
                        .unwrap_or_else(|| {
                            protocol::DPI_LEVELS
                                .iter()
                                .position(|&(level, _)| Some(level) == protocol::level_for_dpi(dpi))
                                .unwrap_or(0)
                        });
                    let mut enabled = profile.dpi[stage].enabled;
                    crate::ui::widgets::Toggle::new(
                        &mut enabled,
                        &format!("{} {}", strings.enabled, stage + 1),
                    )
                    .show(ui);
                    let changed = ui
                        .add_enabled(
                            enabled,
                            egui::Slider::new(&mut level, 0..=protocol::DPI_LEVELS.len() - 1)
                                .custom_formatter(|value, _| {
                                    format!("{} DPI", protocol::DPI_LEVELS[value as usize].1)
                                })
                                .custom_parser(|text| {
                                    let dpi =
                                        text.trim().trim_end_matches("DPI").trim().parse().ok()?;
                                    let level = protocol::level_for_dpi(dpi)?;
                                    protocol::DPI_LEVELS
                                        .iter()
                                        .position(|&(candidate, _)| candidate == level)
                                        .map(|index| index as f64)
                                }),
                        )
                        .changed();
                    if changed {
                        profile.dpi[stage].dpi = protocol::DPI_LEVELS[level].1;
                    }
                    ui.radio_value(&mut profile.active_stage, stage as u8, strings.active);
                    profile.dpi[stage].enabled = enabled;
                });
            }
        });
    }

    pub(crate) fn led_section(&mut self, ui: &mut egui::Ui) {
        let strings = self.strings();
        let language = self.settings.language;
        let off_hint = self.text(
            "El brillo no se usa con el efecto apagado.",
            "Brightness does not apply when the effect is off.",
        );
        crate::ui::widgets::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(strings.led).strong());
            ui.add_space(4.0);
            ui.vertical(|ui| {
                let profile = self.settings.active_mut();
                let original_mode = profile.led_mode;
                let mut mode = original_mode;
                ui.horizontal(|ui| {
                    ui.label(strings.led_mode);
                    egui::ComboBox::from_id_salt("led-mode")
                        .selected_text(i18n::led_label(mode, language))
                        .show_ui(ui, |ui| {
                            for candidate in LedMode::ALL {
                                ui.selectable_value(
                                    &mut mode,
                                    candidate,
                                    i18n::led_label(candidate, language),
                                );
                            }
                        });
                });
                profile.led_mode = mode;
                if mode != original_mode {
                    ui.ctx().request_repaint();
                }
                let mut brightness = f32::from(profile.led_brightness);
                if ui
                    .add_enabled(
                        mode != LedMode::Off,
                        crate::ui::widgets::ProgressSlider::new(
                            &mut brightness,
                            0.0..=f32::from(protocol::LED_MAX_BRIGHTNESS),
                            strings.brightness,
                        )
                        .suffix(" / 127"),
                    )
                    .changed()
                {
                    profile.led_brightness = brightness.round() as u8;
                    ui.ctx().request_repaint();
                }
                if mode == LedMode::Off {
                    ui.label(off_hint);
                }
            });
        });
    }

    pub(crate) fn fire_section(&mut self, ui: &mut egui::Ui) {
        let strings = self.strings();
        crate::ui::widgets::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(secondary(ui, strings.rapid_fire_hint).small());
            ui.add_space(4.0);
            let profile = self.settings.active_mut();
            let mut fire_ms = f32::from(profile.fire_ms);
            if ui
                .add(
                    crate::ui::widgets::ProgressSlider::new(
                        &mut fire_ms,
                        0.0..=300.0,
                        strings.rapid_fire,
                    )
                    .suffix(strings.milliseconds),
                )
                .changed()
            {
                profile.fire_ms = fire_ms.round() as u16;
            }
            ui.label(
                secondary(
                    ui,
                    format!(
                        "HID 0x{:02x}",
                        protocol::fire_interval(profile.fire_ms).as_bytes()[3]
                    ),
                )
                .small(),
            );
            ui.separator();
            ui.label(self.text(
                "Tasa de sondeo · No verificada",
                "Polling rate · Unverified",
            ));
        });
    }

    pub(crate) fn log_section(&mut self, ui: &mut egui::Ui) {
        let strings = self.strings();
        egui::CollapsingHeader::new(strings.log)
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.button(strings.clear_log).clicked() {
                        self.log.clear();
                    }
                });
                egui::ScrollArea::vertical()
                    .max_height(160.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.log {
                            ui.add(egui::Label::new(egui::RichText::new(line).monospace()).wrap());
                        }
                    });
            });
    }

    pub(crate) fn import_section(&mut self, ui: &mut egui::Ui) {
        let strings = self.strings();
        crate::ui::widgets::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(strings.import_ini).strong());
            ui.label(secondary(ui, strings.import_ini_hint).small());
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.ini_path)
                        .desired_width(420.0)
                        .hint_text("config.ini"),
                );
                if ui.button(strings.import_ini).clicked() {
                    self.import_ini();
                }
            });
        });
    }
}

impl eframe::App for JrMouseApp {
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive();
        if self.busy && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.close_after_request = true;
        } else if !self.busy && self.close_after_request {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.apply_theme(ctx);

        // Auto-dismiss toasts after a few seconds.
        if let Some((_, at)) = &self.toast {
            if at.elapsed() > Duration::from_secs_f32(TOAST_SECS) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(
                    Duration::from_secs_f32(TOAST_SECS).saturating_sub(at.elapsed()),
                );
            }
        }

        self.top_bar(ctx);
        self.bottom_bar(ctx);

        let mode = crate::ui::layout::classify(ctx.available_rect().width());
        let sidebar_width = match mode {
            crate::ui::layout::LayoutMode::Wide => 176.0,
            crate::ui::layout::LayoutMode::Compact => 60.0,
        };
        let palette = crate::ui::theme::Palette::current(ctx);
        egui::SidePanel::left("navigation")
            .exact_width(sidebar_width)
            .frame(
                egui::Frame::none()
                    .fill(palette.surface)
                    .inner_margin(egui::Margin::symmetric(8.0, 0.0)),
            )
            .resizable(false)
            .show(ctx, |ui| {
                let language = *self.strings();
                if let Some(page) =
                    crate::ui::navigation::show_sidebar(ui, self.selected_page, language)
                {
                    self.selected_page = page;
                }
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(palette.background)
                    .inner_margin(egui::Margin::symmetric(22.0, 16.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(self.selected_page)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_enabled_ui(!self.busy, |ui| crate::ui::pages::show(self, ui));
                    });
            });
    }
}

fn default_ini_path() -> String {
    "config.ini".to_string()
}

#[cfg(test)]
mod tests {
    use super::JrMouseApp;
    use crate::ui::navigation::Page;
    use jrmouse_core::settings::{Language, Settings, Theme};

    fn test_app() -> JrMouseApp {
        let settings = Settings::default();
        JrMouseApp {
            saved: settings.clone(),
            settings,
            connected: false,
            worker: None,
            busy: false,
            close_after_request: false,
            #[cfg(windows)]
            launch_at_sign_in: None,
            log: Vec::new(),
            ini_path: String::new(),
            toast: None,
            theme_applied: None,
            selected_button: 1,
            selected_page: Page::Home,
        }
    }

    #[test]
    fn changing_page_does_not_change_profile_state_or_hid_reports() {
        let mut app = test_app();
        let original_settings = app.settings.clone();
        let original_reports = app.settings.active().reports();

        app.selected_page = Page::Dpi;

        assert_eq!(app.selected_page, Page::Dpi);
        assert_eq!(app.settings, original_settings);
        assert_eq!(app.settings.active().reports(), original_reports);
    }

    #[test]
    fn macros_page_does_not_mutate_settings() {
        let mut app = test_app();
        let original_settings = app.settings.clone();

        app.selected_page = Page::Macros;

        assert_eq!(app.settings, original_settings);
    }

    #[test]
    fn offline_apply_leaves_pending_edits_available_for_cancel() {
        let mut app = test_app();
        let original = app.settings.clone();
        app.settings.active_mut().name = "Test edit".into();
        app.apply();
        assert_eq!(app.settings.active().name, "Test edit");
        assert_eq!(app.saved, original);
        assert_eq!(app.toast.as_ref().unwrap().0, app.strings().not_found);
        app.cancel();
        assert_eq!(app.settings, original);
    }

    #[test]
    fn in_flight_apply_is_not_enqueued_twice() {
        let mut app = test_app();
        let (requests, queue) = std::sync::mpsc::channel();
        let (_results, replies) = std::sync::mpsc::channel();
        app.worker = Some((requests, replies));
        app.connected = true;
        app.apply();
        app.apply();
        assert!(matches!(queue.try_recv(), Ok(super::Request::Apply(_))));
        assert!(queue.try_recv().is_err());
        assert!(app.busy);
    }

    #[test]
    fn every_page_fits_compact_and_wide_viewports_at_common_scales() {
        for (window_width, height, sidebar_width) in [
            (800.0_f32, 600.0, 60.0_f32),
            (960.0, 800.0, 176.0),
            (1280.0, 720.0, 176.0),
        ] {
            for scale in [1.0_f32, 1.25, 1.5] {
                for language in [Language::Es, Language::En] {
                    for theme in [Theme::Light, Theme::Dark, Theme::System] {
                        for page in Page::ALL {
                            let mut app = test_app();
                            app.settings.language = language;
                            app.settings.theme = theme;
                            app.selected_page = page;
                            let context = crate::egui::Context::default();
                            context.set_pixels_per_point(scale);
                            let screen = crate::egui::Rect::from_min_size(
                                crate::egui::Pos2::ZERO,
                                crate::egui::Vec2::new(window_width, height),
                            );
                            let mut content_rect = crate::egui::Rect::NOTHING;
                            let mut viewport_rect = crate::egui::Rect::NOTHING;

                            let _ =
                                context.run(
                                    crate::egui::RawInput {
                                        screen_rect: Some(screen),
                                        ..Default::default()
                                    },
                                    |ctx| {
                                        crate::ui::theme::install(ctx, theme);
                                        crate::egui::SidePanel::left("test-navigation")
                                            .exact_width(sidebar_width)
                                            .resizable(false)
                                            .show(ctx, |ui| {
                                                crate::ui::navigation::show_sidebar(
                                                    ui,
                                                    page,
                                                    *crate::i18n::strings(language),
                                                );
                                            });
                                        crate::egui::CentralPanel::default()
                                            .frame(crate::egui::Frame::none().inner_margin(
                                                crate::egui::Margin::symmetric(22.0, 16.0),
                                            ))
                                            .show(ctx, |ui| {
                                                viewport_rect = ui.available_rect_before_wrap();
                                                let output = crate::egui::ScrollArea::vertical()
                                                    .show(ui, |page_ui| {
                                                        crate::ui::pages::show(&mut app, page_ui);
                                                        page_ui.min_rect()
                                                    });
                                                content_rect = output.inner;
                                            });
                                    },
                                );

                            assert!(
                                content_rect.right() <= viewport_rect.right() + 1.0,
                                "page {page:?} overflows at window {window_width}px, scale {scale}, {language:?}/{theme:?}: content right {}, viewport right {}",
                                content_rect.right(),
                                viewport_rect.right()
                            );
                        }
                    }
                }
            }
        }
    }
}
