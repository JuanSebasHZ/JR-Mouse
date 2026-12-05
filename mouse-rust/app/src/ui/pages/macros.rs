use crate::{app::JrMouseApp, egui::Ui, i18n::Strings, ui::widgets};

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    show_message(ui, *app.strings());
}

pub(super) fn show_message(ui: &mut Ui, strings: Strings) {
    widgets::card(ui, |ui| {
        ui.label(strings.macros_unavailable);
    });
}
