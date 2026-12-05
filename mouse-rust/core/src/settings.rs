//! Persisted user settings (profiles, language, theme).
//!
//! The original application stores its state in a GBK-ish `config.ini` with
//! `//` comments. This crate uses JSON instead, but can import the vendor file
//! so existing users keep their button layout and DPI stages.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::protocol::{self, ApplyProfile, ButtonAction, LedMode, Report};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Es,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Es, Language::En];

    pub fn label(self) -> &'static str {
        match self {
            Language::Es => "Español",
            Language::En => "English",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Light, Theme::Dark, Theme::System];

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Theme::Light, Language::Es) => "Claro",
            (Theme::Dark, Language::Es) => "Oscuro",
            (Theme::System, Language::Es) => "Sistema",
            (Theme::Light, Language::En) => "Light",
            (Theme::Dark, Language::En) => "Dark",
            (Theme::System, Language::En) => "System",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DpiStage {
    pub dpi: u16,
    pub enabled: bool,
}

impl DpiStage {
    pub fn level(&self) -> Option<u8> {
        protocol::level_for_dpi(self.dpi)
    }
}

impl Default for DpiStage {
    fn default() -> Self {
        Self {
            dpi: protocol::MIN_DPI,
            enabled: true,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub buttons: BTreeMap<u8, ButtonAction>,
    pub fire_ms: u16,
    pub dpi: [DpiStage; 4],
    pub active_stage: u8,
    pub led_mode: LedMode,
    pub led_brightness: u8,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: String::from("Oficina"),
            buttons: default_buttons(),
            fire_ms: 50,
            dpi: [
                DpiStage {
                    dpi: 1200,
                    enabled: true,
                },
                DpiStage {
                    dpi: 2400,
                    enabled: true,
                },
                DpiStage {
                    dpi: 4800,
                    enabled: true,
                },
                DpiStage {
                    dpi: 7200,
                    enabled: true,
                },
            ],
            active_stage: 0,
            led_mode: LedMode::Slow,
            led_brightness: protocol::LED_MAX_BRIGHTNESS,
        }
    }
}

fn default_buttons() -> BTreeMap<u8, ButtonAction> {
    // Physical buttons observed in the vendor capture, paired with the
    // action bytes it sent for the default profile (FUN_00417be0).
    BTreeMap::from([
        (1, ButtonAction::Left),
        (2, ButtonAction::Middle),
        (3, ButtonAction::Right),
        (4, ButtonAction::Back),
        (5, ButtonAction::Forward),
        (6, ButtonAction::DpiPlus),
        (8, ButtonAction::DpiLoop),
    ])
}

impl Profile {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// All reports sent by an "Apply" click, in the vendor order.
    pub fn reports(&self) -> Vec<Report> {
        let buttons: Vec<(u8, ButtonAction)> = self.buttons.iter().map(|(b, a)| (*b, *a)).collect();
        let dpi: Vec<(u8, u8)> = self
            .dpi
            .iter()
            .enumerate()
            .filter_map(|(stage, value)| value.level().map(|level| (stage as u8, level)))
            .collect();
        protocol::apply_reports(&ApplyProfile {
            buttons: &buttons,
            fire_ms: self.fire_ms,
            active_stage: self.active_stage,
            dpi: &dpi,
            led: (self.led_mode, self.led_brightness),
        })
    }

    /// Parse the vendor `config.ini` (best effort).
    pub fn from_vendor_ini(text: &str) -> Option<Self> {
        let sections = parse_ini(text);
        let keymap = sections.get("KEYMAP")?;
        let ui = sections
            .get("KEY_UIFC")
            .or_else(|| sections.get("KEYMAP"))?;
        // Section names are normalised to upper case by `parse_ini`.
        let config = sections
            .get("CONFIG1")
            .or_else(|| sections.get("CFGRESET1"))
            .or_else(|| sections.get("CONFIG2"))
            .or_else(|| sections.get("CFGRESET2"))
            .unwrap_or(keymap);

        let mut buttons = BTreeMap::new();
        for index in 1..=9u8 {
            let map_key = format!("K{index}_MAP");
            let val_key = format!("K{index}_INIT_VAL");
            let button = keymap.get(&map_key).and_then(|v| v.parse::<u8>().ok());
            let action = ui
                .get(&val_key)
                .and_then(|v| v.parse::<u8>().ok())
                .and_then(ButtonAction::from_internal);
            if let (Some(button), Some(action)) = (button, action) {
                buttons.insert(button, action);
            }
        }

        if buttons.is_empty()
            && !config.contains_key("LED_STATUS")
            && !config.contains_key("FIRE_TIME")
            && !config.contains_key("DPI_F_SET0")
        {
            return None;
        }

        let mut profile = Self::default();
        if !buttons.is_empty() {
            profile.buttons = buttons;
        }
        if let Some(value) = config.get("LED_STATUS").and_then(|v| v.parse::<u8>().ok()) {
            if let Some(mode) = LedMode::from_index(value) {
                profile.led_mode = mode;
            }
        }
        if let Some(value) = config.get("FIRE_TIME").and_then(|v| v.parse::<u16>().ok()) {
            profile.fire_ms = value;
        }
        if let Some(value) = config.get("DPI_LEVEL").and_then(|v| v.parse::<u8>().ok()) {
            profile.active_stage = value.min(3);
        }
        for (stage, slot) in profile.dpi.iter_mut().enumerate() {
            let key = format!("DPI_F_SET{stage}");
            if let Some(f_index) = config.get(&key).and_then(|v| v.parse::<u8>().ok()) {
                if let Some(level) = protocol::level_for_f_index(f_index) {
                    if let Some(dpi) = protocol::dpi_for_level(level) {
                        slot.dpi = dpi;
                    }
                }
            }
        }
        Some(profile)
    }
}

/// Parse a simple INI file, stripping `//` comments and surrounding spaces.
fn parse_ini(text: &str) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut current = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            if let Some(end) = rest.find(']') {
                current = rest[..end].trim().to_ascii_uppercase();
                // The vendor app appends `//comment` after the closing `]`.
                sections.entry(current.clone()).or_default();
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.split("//").next().unwrap_or("").trim();
        sections
            .entry(current.clone())
            .or_default()
            .insert(key.trim().to_ascii_uppercase(), value.to_string());
    }
    sections
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub language: Language,
    pub theme: Theme,
    pub active_profile: usize,
    pub profiles: [Profile; 4],
    #[serde(default = "keep_in_tray_default")]
    pub keep_in_tray: bool,
}

fn keep_in_tray_default() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::Es,
            theme: Theme::System,
            active_profile: 0,
            profiles: [
                Profile::new("Oficina"),
                Profile::new("Juego I"),
                Profile::new("Juego II"),
                Profile::new("Multimedia"),
            ],
            keep_in_tray: keep_in_tray_default(),
        }
    }
}

impl Settings {
    pub const DEFAULT_PROFILE_NAMES: [&'static str; 4] =
        ["Oficina", "Juego I", "Juego II", "Multimedia"];

    pub fn profile_names(&self) -> [&str; 4] {
        [
            self.profiles[0].name.as_str(),
            self.profiles[1].name.as_str(),
            self.profiles[2].name.as_str(),
            self.profiles[3].name.as_str(),
        ]
    }

    pub fn active(&self) -> &Profile {
        &self.profiles[self.active_profile.min(3)]
    }

    pub fn active_mut(&mut self) -> &mut Profile {
        let index = self.active_profile.min(3);
        &mut self.profiles[index]
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = self.to_json().map_err(std::io::Error::other)?;
        std::fs::write(path, json)
    }

    pub fn load(path: &Path) -> std::io::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn load_or_default(path: &Path) -> Self {
        Self::load(path).unwrap_or_default()
    }

    /// Conventional location: `%APPDATA%\JRMouse\settings.json`.
    pub fn default_path() -> std::path::PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("JRMouse").join("settings.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_parser_strips_comments_and_normalises_keys() {
        let parsed = parse_ini("[Config1]  //hello\nK0 = 1 //x\nLED_STATUS=2\n");
        let section = parsed.get("CONFIG1").unwrap();
        assert_eq!(section.get("K0").map(String::as_str), Some("1"));
        assert_eq!(section.get("LED_STATUS").map(String::as_str), Some("2"));
    }

    #[test]
    fn unknown_led_status_keeps_the_default() {
        let ini = "[KEYMAP]\nK1_MAP=1\n[KEY_UIFC]\nK1_INIT_VAL=1\n[Config1]\nLED_STATUS=99\n";
        let p = Profile::from_vendor_ini(ini).unwrap();
        assert_eq!(p.led_mode, LedMode::Slow);
    }
}
