use crate::{app::JrMouseApp, egui::Ui, ui::widgets};

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    let hint = app.text(
        "Selecciona uno de los cuatro perfiles. Aplicar envía el perfil seleccionado.",
        "Choose one of four profiles. Apply sends the selected profile.",
    );
    ui.label(hint);
    widgets::card(ui, |ui| {
        app.profiles(ui);
        app.profile_name(ui);
    });
    ui.add_space(8.0);
    app.import_section(ui);
}
