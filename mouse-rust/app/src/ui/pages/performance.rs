use crate::{app::JrMouseApp, egui::Ui};

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    app.fire_section(ui);
}
