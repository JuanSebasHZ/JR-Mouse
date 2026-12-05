//! Minimal ES/EN translations for the user interface.
//!
//! The vendor app was Spanish-only; this replacement ships both languages and
//! keeps the Spanish strings as the primary wording so existing users feel at
//! home.

use jrmouse_core::settings::Language;

#[cfg(test)]
mod tests {
    use super::strings;
    use crate::ui::navigation::Page;
    use jrmouse_core::settings::Language;

    #[test]
    fn all_pages_and_unavailable_macros_are_localized() {
        for language in [Language::Es, Language::En] {
            let strings = strings(language);
            for page in Page::ALL {
                assert!(!strings.page_label(page).is_empty());
            }
            assert!(!strings.macros_unavailable.is_empty());
        }
        assert_ne!(
            strings(Language::Es).macros_unavailable,
            strings(Language::En).macros_unavailable
        );
    }
}

use crate::ui::navigation::Page;

/// Every user-facing string, one field per label.
#[derive(Clone, Copy)]
pub struct Strings {
    pub window_title: &'static str,
    pub subtitle: &'static str,
    pub connected: &'static str,
    pub disconnected: &'static str,
    pub refresh: &'static str,
    pub language: &'static str,
    pub theme: &'static str,
    pub profiles: &'static str,
    pub rename_hint: &'static str,
    pub button: &'static str,
    pub action: &'static str,
    pub dpi: &'static str,
    pub dpi_hint: &'static str,
    pub enabled: &'static str,
    pub active: &'static str,
    pub led: &'static str,
    pub led_mode: &'static str,
    pub brightness: &'static str,
    pub rapid_fire: &'static str,
    pub rapid_fire_hint: &'static str,
    pub milliseconds: &'static str,
    pub apply: &'static str,
    pub cancel: &'static str,
    pub applied: &'static str,
    pub not_found: &'static str,
    pub import_ini: &'static str,
    pub import_ini_hint: &'static str,
    pub import_ok: &'static str,
    pub import_failed: &'static str,
    pub log: &'static str,
    pub clear_log: &'static str,
    pub settings_saved: &'static str,
    pub settings_failed: &'static str,
    pub button_left: &'static str,
    pub button_middle: &'static str,
    pub button_right: &'static str,
    pub button_back: &'static str,
    pub button_forward: &'static str,
    pub button_dpi_plus: &'static str,
    pub button_dpi_minus: &'static str,
    pub button_dpi_loop: &'static str,
    pub button_boss: &'static str,
    pub button_fire: &'static str,
    pub led_slow: &'static str,
    pub led_fast: &'static str,
    pub led_static: &'static str,
    pub led_off: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub theme_system: &'static str,
    pub version: &'static str,
    pub vendor_note: &'static str,
    pub page_home: &'static str,
    pub page_buttons: &'static str,
    pub page_dpi: &'static str,
    pub page_lighting: &'static str,
    pub page_performance: &'static str,
    pub page_macros: &'static str,
    pub page_settings: &'static str,
    pub macros_unavailable: &'static str,
}

pub const ES: Strings = Strings {
    window_title: "JR Mouse",
    subtitle: "Configuración del ratón JR CTMGJR-017",
    connected: "Ratón conectado",
    disconnected: "Ratón no detectado",
    refresh: "Buscar ratón",
    language: "Idioma",
    theme: "Tema",
    profiles: "Perfiles",
    rename_hint: "Nombre del perfil",
    button: "Botón",
    action: "Acción",
    dpi: "DPI",
    dpi_hint: "Cuatro niveles de sensibilidad. Aplica los cambios para enviarlos al ratón.",
    enabled: "Activar",
    active: "Activo",
    led: "Iluminación",
    led_mode: "Efecto",
    brightness: "Brillo",
    rapid_fire: "Velocidad de disparo",
    rapid_fire_hint: "Intervalo del disparo rápido automático.",
    milliseconds: " ms",
    apply: "Aplicar cambios",
    cancel: "Cancelar",
    applied: "Configuración enviada al ratón",
    not_found: "No se encontró el ratón. Comprueba que está conectado.",
    import_ini: "Importar config.ini original",
    import_ini_hint: "Indica la ruta a tu propio archivo config.ini de la aplicación original.",
    import_ok: "config.ini importado",
    import_failed: "No se pudo leer config.ini",
    log: "Registro",
    clear_log: "Vaciar",
    settings_saved: "Preferencias guardadas",
    settings_failed: "No se pudieron guardar las preferencias",
    button_left: "Izquierdo",
    button_middle: "Central",
    button_right: "Derecho",
    button_back: "Atrás",
    button_forward: "Adelante",
    button_dpi_plus: "Subir DPI",
    button_dpi_minus: "Bajar DPI",
    button_dpi_loop: "Cambiar DPI",
    button_boss: "Modo jefe",
    button_fire: "Disparo rápido",
    led_slow: "Lento",
    led_fast: "Rápido",
    led_static: "Fijo",
    led_off: "Apagado",
    theme_light: "Claro",
    theme_dark: "Oscuro",
    theme_system: "Sistema",
    version: "Versión",
    vendor_note:
        "Reemplazo libre y moderno del software original. No modifica la instalación original.",
    page_home: "Inicio",
    page_buttons: "Botones",
    page_dpi: "Sensibilidad",
    page_lighting: "Iluminación",
    page_performance: "Rendimiento",
    page_macros: "Macros",
    page_settings: "Ajustes",
    macros_unavailable: "Las macros no están disponibles: su funcionamiento no ha sido verificado.",
};

pub const EN: Strings = Strings {
    window_title: "JR Mouse",
    subtitle: "Configuration for the JR CTMGJR-017 mouse",
    connected: "Mouse connected",
    disconnected: "Mouse not detected",
    refresh: "Find mouse",
    language: "Language",
    theme: "Theme",
    profiles: "Profiles",
    rename_hint: "Profile name",
    button: "Button",
    action: "Action",
    dpi: "DPI",
    dpi_hint: "Four sensitivity levels. Apply sends them to the mouse.",
    enabled: "Enable",
    active: "Active",
    led: "Lighting",
    led_mode: "Effect",
    brightness: "Brightness",
    rapid_fire: "Rapid fire",
    rapid_fire_hint: "Automatic rapid-fire interval.",
    milliseconds: " ms",
    apply: "Apply changes",
    cancel: "Cancel",
    applied: "Settings sent to the mouse",
    not_found: "Mouse not found. Check that it is connected.",
    import_ini: "Import original config.ini",
    import_ini_hint: "Enter the path to your own config.ini from the original application.",
    import_ok: "config.ini imported",
    import_failed: "Could not read config.ini",
    log: "Log",
    clear_log: "Clear",
    settings_saved: "Preferences saved",
    settings_failed: "Could not save preferences",
    button_left: "Left",
    button_middle: "Middle",
    button_right: "Right",
    button_back: "Back",
    button_forward: "Forward",
    button_dpi_plus: "DPI up",
    button_dpi_minus: "DPI down",
    button_dpi_loop: "Cycle DPI",
    button_boss: "Boss mode",
    button_fire: "Rapid fire",
    led_slow: "Slow",
    led_fast: "Fast",
    led_static: "Static",
    led_off: "Off",
    theme_light: "Light",
    theme_dark: "Dark",
    theme_system: "System",
    version: "Version",
    vendor_note: "Free modern replacement for the original software. The original installation is left untouched.",
    page_home: "Home",
    page_buttons: "Buttons",
    page_dpi: "Sensitivity",
    page_lighting: "Lighting",
    page_performance: "Performance",
    page_macros: "Macros",
    page_settings: "Settings",
    macros_unavailable: "Macros are unavailable because their behavior has not been verified.",
};

impl Strings {
    pub fn page_label(self, page: Page) -> &'static str {
        match page {
            Page::Home => self.page_home,
            Page::Buttons => self.page_buttons,
            Page::Dpi => self.page_dpi,
            Page::Lighting => self.page_lighting,
            Page::Performance => self.page_performance,
            Page::Macros => self.page_macros,
            Page::Profiles => self.profiles,
            Page::Settings => self.page_settings,
        }
    }
}

pub fn localized(language: Language, es: &'static str, en: &'static str) -> &'static str {
    match language {
        Language::Es => es,
        Language::En => en,
    }
}

pub fn strings(language: Language) -> &'static Strings {
    match language {
        Language::Es => &ES,
        Language::En => &EN,
    }
}

/// Localised label for a button action.
pub fn action_label(action: ButtonAction, language: Language) -> &'static str {
    let s = strings(language);
    match action {
        ButtonAction::Left => s.button_left,
        ButtonAction::Middle => s.button_middle,
        ButtonAction::Right => s.button_right,
        ButtonAction::Back => s.button_back,
        ButtonAction::Forward => s.button_forward,
        ButtonAction::DpiPlus => s.button_dpi_plus,
        ButtonAction::DpiMinus => s.button_dpi_minus,
        ButtonAction::DpiLoop => s.button_dpi_loop,
        ButtonAction::Boss => s.button_boss,
        ButtonAction::Fire => s.button_fire,
    }
}

use jrmouse_core::protocol::{ButtonAction, LedMode};

/// Localised label for an LED mode.
pub fn led_label(mode: LedMode, language: Language) -> &'static str {
    let s = strings(language);
    match mode {
        LedMode::Slow => s.led_slow,
        LedMode::Fast => s.led_fast,
        LedMode::Static => s.led_static,
        LedMode::Off => s.led_off,
    }
}
