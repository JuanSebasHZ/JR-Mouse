use crate::app::JrMouseApp;
use crate::egui::{self, RichText, Ui};
use crate::i18n;
use crate::ui::theme::secondary;
use crate::ui::{device_art, icons, layout, navigation::Page, theme::Palette, widgets};

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    let strings = app.strings();
    let profile = app.settings.active();
    let stage = profile.dpi.get(usize::from(profile.active_stage));
    let sensitivity = stage.filter(|stage| stage.enabled).map_or_else(
        || app.text("No disponible", "Unavailable").into(),
        |stage| format!("{} DPI", stage.dpi),
    );
    let summaries = [
        (
            Page::Dpi,
            sensitivity,
            app.text("Nivel de inicio del perfil", "Profile starting stage"),
        ),
        (
            Page::Lighting,
            i18n::led_label(profile.led_mode, app.settings.language).into(),
            app.text("Estado físico no confirmado", "Physical state unconfirmed"),
        ),
        (
            Page::Performance,
            format!("{} ms", profile.fire_ms),
            strings.rapid_fire,
        ),
    ];
    let mut button = None;
    let mut destination = None;
    layout::split(
        ui,
        |ui| {
            widgets::card(ui, |ui| {
                ui.label(
                    secondary(ui, app.text("VISTA DEL DISPOSITIVO", "DEVICE VIEW")).size(12.0),
                );
                button =
                    device_art::show(ui, app.selected_button, Palette::current(ui.ctx()).accent);
                ui.label(
                    secondary(
                        ui,
                        app.text(
                            "Esquema interactivo · K1–K6 / K8",
                            "Interactive diagram · K1–K6 / K8",
                        ),
                    )
                    .size(12.0),
                );
            });
        },
        |ui| {
            for (page, value, hint) in summaries {
                widgets::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (icon, _) =
                            ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                        icons::paint(
                            ui.painter(),
                            icon,
                            page.icon(),
                            Palette::current(ui.ctx()).accent,
                        );
                        if ui.link(strings.page_label(page)).clicked() {
                            destination = Some(page);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(value).size(21.0).strong());
                        });
                    });
                    ui.label(secondary(ui, hint).size(12.0));
                });
            }
        },
    );
    ui.add_space(4.0);
    widgets::card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.button(strings.profiles).clicked() {
                destination = Some(Page::Profiles);
            }
            app.profiles(ui);
        });
    });
    if let Some(button) = button {
        app.selected_button = button;
        destination = Some(Page::Buttons);
    }
    if let Some(page) = destination {
        app.selected_page = page;
    }
}
