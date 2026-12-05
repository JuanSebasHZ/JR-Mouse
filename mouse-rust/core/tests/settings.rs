use std::collections::BTreeMap;

use jrmouse_core::protocol::{ButtonAction, LedMode};
use jrmouse_core::settings::{Language, Profile, Settings, Theme};

#[test]
fn defaults_mirror_the_vendor_profile_names() {
    let settings = Settings::default();
    assert_eq!(
        settings.profile_names(),
        ["Oficina", "Juego I", "Juego II", "Multimedia"]
    );
    assert_eq!(settings.active_profile, 0);
    assert_eq!(settings.language, Language::Es);
    assert_eq!(settings.theme, Theme::System);
}

#[test]
fn default_profile_uses_the_observed_button_assignments() {
    let profile = &Settings::default().profiles[0];
    let expected = [
        (1u8, ButtonAction::Left),
        (2, ButtonAction::Middle),
        (3, ButtonAction::Right),
        (4, ButtonAction::Back),
        (5, ButtonAction::Forward),
        (6, ButtonAction::DpiPlus),
        (8, ButtonAction::DpiLoop),
    ];
    for (button, action) in expected {
        assert_eq!(profile.buttons.get(&button), Some(&action));
    }
}

#[test]
fn default_dpi_stages_match_the_vendor_grid() {
    let profile = &Settings::default().profiles[0];
    let dpis: Vec<u16> = profile.dpi.iter().map(|s| s.dpi).collect();
    assert_eq!(dpis, vec![1200, 2400, 4800, 7200]);
    assert!(profile.dpi.iter().all(|s| s.enabled));
    assert_eq!(profile.active_stage, 0);
    assert_eq!(profile.led_mode, LedMode::Slow);
    assert_eq!(profile.fire_ms, 50);
}

#[test]
fn settings_json_round_trip_preserves_everything() {
    let mut original = Settings {
        language: Language::En,
        theme: Theme::Dark,
        active_profile: 2,
        ..Settings::default()
    };
    original.profiles[2].fire_ms = 120;
    original.profiles[2].buttons.insert(7, ButtonAction::Boss);
    original.profiles[2].dpi[1].dpi = 1600;
    original.profiles[2].dpi[1].enabled = false;

    let json = original.to_json().unwrap();
    let decoded = Settings::from_json(&json).unwrap();
    assert_eq!(decoded.language, Language::En);
    assert_eq!(decoded.theme, Theme::Dark);
    assert_eq!(decoded.active_profile, 2);
    assert_eq!(decoded.profiles[2].fire_ms, 120);
    assert_eq!(
        decoded.profiles[2].buttons.get(&7),
        Some(&ButtonAction::Boss)
    );
    assert_eq!(decoded.profiles[2].dpi[1].dpi, 1600);
    assert!(!decoded.profiles[2].dpi[1].enabled);
}

#[test]
fn save_and_load_round_trip_through_a_file() {
    let dir = std::env::temp_dir().join(format!("jrmouse-settings-test-{}", std::process::id()));
    let path = dir.join("settings.json");
    let _ = std::fs::remove_dir_all(&dir);

    let mut settings = Settings {
        language: Language::En,
        ..Settings::default()
    };
    settings.profiles[0].fire_ms = 64;
    settings.save(&path).unwrap();

    let loaded = Settings::load(&path).unwrap();
    assert_eq!(loaded.language, Language::En);
    assert_eq!(loaded.profiles[0].fire_ms, 64);

    let fallback = Settings::load_or_default(&dir.join("missing.json"));
    assert_eq!(fallback.language, Language::Es);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn profile_reports_follow_the_vendor_apply_order() {
    let profile = &Settings::default().profiles[0];
    let reports = profile.reports();
    let commands: Vec<u8> = reports.iter().map(|r| r.command()).collect();
    assert_eq!(
        commands,
        vec![
            0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10, // seven mapped buttons
            0x12, // fire interval
            0x11, // commit
            0x09, 0x09, 0x09, 0x09, // four DPI stages
            0x13, // LED
        ]
    );

    // The DPI reports must carry the levels recovered from the vendor table.
    let dpi_bytes: Vec<(u8, u8)> = reports
        .iter()
        .filter(|r| r.command() == 0x09)
        .map(|r| (r.as_bytes()[3], r.as_bytes()[2]))
        .collect();
    assert_eq!(
        dpi_bytes,
        vec![(0x68, 0x00), (0xc9, 0x00), (0xfa, 0x00), (0x2b, 0x40)]
    );
}

#[test]
fn buttons_are_sorted_by_physical_index_in_the_apply_sequence() {
    let profile = Profile {
        buttons: BTreeMap::from([
            (8, ButtonAction::DpiLoop),
            (1, ButtonAction::Left),
            (3, ButtonAction::Right),
        ]),
        ..Profile::default()
    };
    let buttons: Vec<(u8, u8)> = profile
        .reports()
        .iter()
        .filter(|r| r.command() == 0x10)
        .map(|r| (r.as_bytes()[2], r.as_bytes()[3]))
        .collect();
    assert_eq!(buttons, vec![(1, 1), (3, 3), (8, 11)]);
}

#[test]
fn imports_a_synthetic_config_ini() {
    // Synthetic fixture for the supported keys and inline comments.
    let ini = r#"
[KEYMAP] // assignments
K1_MAP=8
K2_MAP=6
[KEY_UIFC] // actions
K1_INIT_VAL=16
K2_INIT_VAL=14

[Config1]
LED_STATUS=2
FIRE_TIME=64
DPI_LEVEL=0
"#;
    let profile = Profile::from_vendor_ini(ini).expect("vendor ini should import");
    assert_eq!(profile.led_mode, LedMode::Static);
    assert_eq!(profile.fire_ms, 64);
    assert_eq!(
        profile.dpi.iter().map(|s| s.dpi).collect::<Vec<_>>(),
        vec![1200, 2400, 4800, 7200]
    );
    assert_eq!(profile.buttons.len(), 2);
    assert_eq!(profile.buttons.get(&8), Some(&ButtonAction::DpiPlus));
    assert_eq!(profile.buttons.get(&6), Some(&ButtonAction::DpiMinus));
}

#[test]
fn vendor_ini_parsing_tolerates_missing_sections() {
    assert!(Profile::from_vendor_ini("").is_none());
    assert!(Profile::from_vendor_ini("[Other]\nX=1\n").is_none());
}
#[test]
fn legacy_settings_keep_the_tray_available_without_rewriting_profiles() {
    let original = jrmouse_core::settings::Settings::default();
    let mut legacy = serde_json::to_value(&original).unwrap();
    legacy.as_object_mut().unwrap().remove("keep_in_tray");
    let restored = jrmouse_core::settings::Settings::from_json(&legacy.to_string()).unwrap();
    assert_eq!(restored, original);
    assert!(restored.keep_in_tray);
}
