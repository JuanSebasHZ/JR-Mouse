use crate::{
    app::JrMouseApp,
    egui::Ui,
    ui::{device_art, theme::Palette, widgets},
};

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    let title = app.text("MAPA DE ASIGNACIONES", "ASSIGNMENT MAP");
    let unavailable = app.strings().macros_unavailable;
    let selected = std::cell::Cell::new(app.selected_button);
    crate::ui::layout::split(
        ui,
        |ui| {
            widgets::card(ui, |ui| {
                ui.label(crate::ui::theme::secondary(ui, title).size(12.0));
                if let Some(index) =
                    device_art::show(ui, selected.get(), Palette::current(ui.ctx()).accent)
                {
                    selected.set(index);
                }
                ui.label(unavailable);
            });
        },
        |ui| {
            app.selected_button = selected.get();
            app.buttons_section(ui);
        },
    );
}
