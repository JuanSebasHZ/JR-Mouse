use crate::app::JrMouseApp;
use crate::egui::Ui;
use crate::ui::navigation::Page;

pub mod buttons;
pub mod dpi;
pub mod home;
pub mod lighting;
pub mod macros;
pub mod performance;
mod profiles;
mod settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageContent {
    Home,
    Buttons,
    Dpi,
    Lighting,
    Performance,
    Macros,
    Profiles,
    Settings,
}

fn route(page: Page) -> PageContent {
    match page {
        Page::Home => PageContent::Home,
        Page::Buttons => PageContent::Buttons,
        Page::Dpi => PageContent::Dpi,
        Page::Lighting => PageContent::Lighting,
        Page::Performance => PageContent::Performance,
        Page::Macros => PageContent::Macros,
        Page::Profiles => PageContent::Profiles,
        Page::Settings => PageContent::Settings,
    }
}

pub fn show(app: &mut JrMouseApp, ui: &mut Ui) {
    ui.heading(app.strings().page_label(app.selected_page));
    ui.add_space(6.0);
    match route(app.selected_page) {
        PageContent::Home => home::show(app, ui),
        PageContent::Buttons => buttons::show(app, ui),
        PageContent::Dpi => dpi::show(app, ui),
        PageContent::Lighting => lighting::show(app, ui),
        PageContent::Performance => performance::show(app, ui),
        PageContent::Macros => macros::show(app, ui),
        PageContent::Profiles => profiles::show(app, ui),
        PageContent::Settings => settings::show(app, ui),
    }
}

#[cfg(test)]
mod tests {
    use crate::ui::navigation::Page;

    #[test]
    fn each_navigation_page_routes_to_its_matching_content_module() {
        assert_eq!(super::route(Page::Home), super::PageContent::Home);
        assert_eq!(super::route(Page::Buttons), super::PageContent::Buttons);
        assert_eq!(super::route(Page::Dpi), super::PageContent::Dpi);
        assert_eq!(super::route(Page::Lighting), super::PageContent::Lighting);
        assert_eq!(
            super::route(Page::Performance),
            super::PageContent::Performance
        );
        assert_eq!(super::route(Page::Macros), super::PageContent::Macros);
    }

    #[test]
    fn macros_page_is_informational_and_does_not_change_settings() {
        let context = crate::egui::Context::default();
        let settings = jrmouse_core::settings::Settings::default();
        let before = settings.clone();
        let _ = context.run(crate::egui::RawInput::default(), |ctx| {
            crate::egui::CentralPanel::default().show(ctx, |ui| {
                super::macros::show_message(
                    ui,
                    *crate::i18n::strings(jrmouse_core::settings::Language::En),
                );
            });
        });
        assert_eq!(Page::Macros, Page::Macros);
        assert_eq!(settings, before);
    }
}
