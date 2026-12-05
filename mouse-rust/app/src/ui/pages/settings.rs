use crate::{app::JrMouseApp, egui::Ui, ui::widgets};
use jrmouse_core::settings::{Language, Theme};

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    let strings = app.strings();
    let mut language = app.settings.language;
    let mut theme = app.settings.theme;
    widgets::card(ui, |ui| {
        ui.label(
            crate::egui::RichText::new(strings.language)
                .size(17.0)
                .strong(),
        );
        ui.horizontal_wrapped(|ui| {
            for value in Language::ALL {
                ui.selectable_value(&mut language, value, value.label());
            }
        });
        ui.add_space(12.0);
        ui.label(
            crate::egui::RichText::new(strings.theme)
                .size(17.0)
                .strong(),
        );
        ui.horizontal_wrapped(|ui| {
            for (value, label) in [
                (Theme::Light, strings.theme_light),
                (Theme::Dark, strings.theme_dark),
                (Theme::System, strings.theme_system),
            ] {
                ui.selectable_value(&mut theme, value, label);
            }
        });
    });
    app.set_preferences(language, theme);
    #[cfg(windows)]
    {
        ui.add_space(8.0);
        widgets::card(ui, |ui| {
            ui.label(
                crate::egui::RichText::new(app.text("Inicio y bandeja", "Startup and tray"))
                    .size(17.0)
                    .strong(),
            );
            let mut startup = app.launch_at_sign_in.unwrap_or(false);
            if ui
                .add_enabled(
                    app.launch_at_sign_in.is_some(),
                    crate::egui::Checkbox::new(
                        &mut startup,
                        app.text(
                            "Iniciar en la bandeja al iniciar sesión",
                            "Start in the tray at sign-in",
                        ),
                    ),
                )
                .changed()
            {
                app.set_launch_at_sign_in(startup);
            }
            let mut keep = app.settings.keep_in_tray;
            if ui
                .checkbox(
                    &mut keep,
                    app.text(
                        "Seguir en la bandeja al cerrar la ventana",
                        "Stay in the tray when closing the window",
                    ),
                )
                .changed()
            {
                app.set_keep_in_tray(keep);
            }
        });
    }
    ui.add_space(8.0);
    widgets::card(ui, |ui| {
        ui.label(
            crate::egui::RichText::new(app.text("Diagnóstico", "Diagnostics"))
                .size(17.0)
                .strong(),
        );
        ui.label(format!(
            "JR Mouse  ·  {} {}",
            strings.version,
            env!("CARGO_PKG_VERSION")
        ));
        ui.label(strings.vendor_note);
        app.log_section(ui);
    });
}
