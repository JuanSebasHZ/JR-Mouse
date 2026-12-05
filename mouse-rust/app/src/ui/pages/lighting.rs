use crate::{
    app::JrMouseApp,
    egui::Ui,
    ui::{device_art, layout, theme::Palette, widgets},
};
use jrmouse_core::protocol::{LedMode, LED_MAX_BRIGHTNESS};

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    let title = app.text("PREVISUALIZACIÓN LOCAL", "LOCAL PREVIEW");
    let hint = app.text("El color y la velocidad independientes no están verificados. El efecto físico no está confirmado.", "Independent color and speed are unverified. The physical effect is unconfirmed.");
    let profile = app.settings.active();
    let intensity = if profile.led_mode == LedMode::Off {
        0.0
    } else {
        f32::from(profile.led_brightness.min(LED_MAX_BRIGHTNESS)) / f32::from(LED_MAX_BRIGHTNESS)
    };
    layout::split(
        ui,
        |ui| {
            widgets::card(ui, |ui| {
                ui.label(crate::ui::theme::secondary(ui, title).size(12.0));
                device_art::preview(
                    ui,
                    Palette::current(ui.ctx()).accent.gamma_multiply(intensity),
                );
                ui.label(hint);
            });
        },
        |ui| app.led_section(ui),
    );
}
