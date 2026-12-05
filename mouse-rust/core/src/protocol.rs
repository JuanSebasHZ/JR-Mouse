//! Typed encoding of the 8-byte Feature Reports used by the mouse.
//!
//! The vendor application talks to interface `MI_01&COL04` exclusively through
//! `HidD_SetFeature` / `HidD_GetFeature` with report id `0x07` and a fixed
//! length of eight bytes. Every sequence implemented here was either captured
//! from the original binary (`reverse-engineering/frida-capture.log`) or
//! recovered from its decompiled code (`PROTOCOL.md`).

/// Report ID used by every command.
pub const REPORT_ID: u8 = 0x07;
/// Feature report length in bytes (including the report ID).
pub const REPORT_LEN: usize = 8;

/// A single 8-byte Feature Report.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Report([u8; REPORT_LEN]);

impl Report {
    pub const fn new(bytes: [u8; REPORT_LEN]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; REPORT_LEN] {
        &self.0
    }

    pub const fn into_bytes(self) -> [u8; REPORT_LEN] {
        self.0
    }

    /// Report id (first byte).
    pub const fn id(&self) -> u8 {
        self.0[0]
    }

    /// Command/opcode (second byte).
    pub const fn command(&self) -> u8 {
        self.0[1]
    }

    /// Build the initial GET used by the vendor app to query the device.
    ///
    /// Observed verbatim: `07 00 80 06 53 2c 02 1f`.
    pub const fn handshake() -> Self {
        Self([REPORT_ID, 0x00, 0x80, 0x06, 0x53, 0x2c, 0x02, 0x1f])
    }

    /// Human readable hex dump, used by the UI log.
    pub fn to_hex(self) -> String {
        let mut out = String::with_capacity(REPORT_LEN * 3);
        for (i, b) in self.0.iter().enumerate() {
            if i != 0 {
                out.push(' ');
            }
            use core::fmt::Write;
            let _ = write!(out, "{b:02x}");
        }
        out
    }
}

impl core::fmt::Debug for Report {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Report").field(&self.to_hex()).finish()
    }
}

/// Actions that a physical button can be remapped to.
///
/// `internal` is the value stored in the vendor `config.ini` (`K*` keys,
/// `KEY_UIFC`); `hid` is the byte actually sent in command `0x10`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, serde::Serialize, serde::Deserialize)]
pub enum ButtonAction {
    Left,
    Middle,
    Right,
    Back,
    Forward,
    Boss,
    Fire,
    DpiMinus,
    DpiLoop,
    DpiPlus,
}

impl ButtonAction {
    pub const ALL: [ButtonAction; 10] = [
        ButtonAction::Left,
        ButtonAction::Middle,
        ButtonAction::Right,
        ButtonAction::Back,
        ButtonAction::Forward,
        ButtonAction::Boss,
        ButtonAction::Fire,
        ButtonAction::DpiMinus,
        ButtonAction::DpiLoop,
        ButtonAction::DpiPlus,
    ];

    /// Value stored in `config.ini` / used internally by the vendor app.
    pub const fn internal(self) -> u8 {
        match self {
            ButtonAction::Left => 1,
            ButtonAction::Middle => 2,
            ButtonAction::Right => 3,
            ButtonAction::Back => 4,
            ButtonAction::Forward => 5,
            ButtonAction::Boss => 12,
            ButtonAction::Fire => 13,
            ButtonAction::DpiMinus => 14,
            ButtonAction::DpiLoop => 15,
            ButtonAction::DpiPlus => 16,
        }
    }

    /// Byte sent in the body of command `0x10`.
    pub const fn hid(self) -> u8 {
        // Codes 12..=16 are shifted down by four; 1..=5 pass through.
        // This matches the translation in FUN_00417be0.
        match self {
            ButtonAction::Left => 1,
            ButtonAction::Middle => 2,
            ButtonAction::Right => 3,
            ButtonAction::Back => 4,
            ButtonAction::Forward => 5,
            ButtonAction::Boss => 8,
            ButtonAction::Fire => 9,
            ButtonAction::DpiMinus => 10,
            ButtonAction::DpiLoop => 11,
            ButtonAction::DpiPlus => 12,
        }
    }

    pub fn from_internal(value: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.internal() == value)
    }
}

/// LED effect identifiers as stored in `LED_STATUS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum LedMode {
    #[default]
    Slow,
    Fast,
    Static,
    Off,
}

impl LedMode {
    pub const ALL: [LedMode; 4] = [LedMode::Slow, LedMode::Fast, LedMode::Static, LedMode::Off];

    /// `config.ini` value (`LED_STATUS`).
    pub const fn index(self) -> u8 {
        match self {
            LedMode::Slow => 0,
            LedMode::Fast => 1,
            LedMode::Static => 2,
            LedMode::Off => 3,
        }
    }

    /// Low nibble added to `0x10` in command `0x13`.
    pub const fn code(self) -> u8 {
        match self {
            LedMode::Slow => 0x0,
            LedMode::Fast => 0x3,
            LedMode::Static => 0x6,
            LedMode::Off => 0x7,
        }
    }

    pub fn from_index(value: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.index() == value)
    }
}

/// Maximum LED brightness byte accepted by the vendor app.
pub const LED_MAX_BRIGHTNESS: u8 = 0x7f;

/// `07 10 <button> <hid-code> 00 00 00 00`
///
/// `button` is the physical button index used by the vendor app (1..=9).
pub const fn button(button: u8, action: ButtonAction) -> Report {
    Report([REPORT_ID, 0x10, button, action.hid(), 0, 0, 0, 0])
}

/// `07 12 00 <ms >> 4> ...` — rapid-fire ("Velocidad de disparo") interval.
///
/// The vendor app stores `FIRE_TIME` in milliseconds (8..=300) and sends
/// `ms / 16` in the third payload byte.
pub const fn fire_interval(ms: u16) -> Report {
    // `ms / 16` fits a byte for every value the vendor UI allows (0..=300).
    let raw = ms / 16;
    let encoded = if raw > u8::MAX as u16 {
        u8::MAX
    } else {
        raw as u8
    };
    Report([REPORT_ID, 0x12, 0x00, encoded, 0, 0, 0, 0])
}

/// `07 11 00 ...` — step sent by the vendor app between the fire interval and
/// the DPI table. The exact semantic is not documented; the payload is always
/// zero in every capture, so it is reproduced verbatim as a commit step.
pub const fn commit() -> Report {
    Report([REPORT_ID, 0x11, 0x00, 0x00, 0, 0, 0, 0])
}

/// `07 09 <hi/active> <level*16 + 8 + stage> ...` — one DPI stage.
///
/// Verified against all four captured reports:
///
/// | stage | level | bytes 2..4 |
/// |-------|-------|------------|
/// | 0     | 6     | `00 68`    |
/// | 1     | 12    | `00 c9`    |
/// | 2     | 15    | `00 fa`    |
/// | 3     | 18    | `40 2b`    |
pub const fn dpi_stage(stage: u8, level: u8, active_stage: u8) -> Report {
    let byte2 = (level >> 4).wrapping_mul(0x40).wrapping_add(active_stage);
    let byte3 = level.wrapping_mul(16).wrapping_add(8).wrapping_add(stage);
    Report([REPORT_ID, 0x09, byte2, byte3, 0, 0, 0, 0])
}

/// `07 13 7f <0x10 + mode> ...` — LED effect and brightness.
pub const fn led(mode: LedMode, brightness: u8) -> Report {
    let brightness = if brightness > LED_MAX_BRIGHTNESS {
        LED_MAX_BRIGHTNESS
    } else {
        brightness
    };
    Report([REPORT_ID, 0x13, brightness, 0x10 + mode.code(), 0, 0, 0, 0])
}

/// Table recovered from the vendor app (VA `0x445f00`): protocol level → DPI.
///
/// Both columns are strictly increasing. Level 11 is intentionally absent:
/// the vendor binary has no branch for it and would return the 200 DPI
/// fallback, so it is not exposed by this crate.
pub const DPI_LEVELS: &[(u8, u16)] = &[
    (1, 200),
    (2, 400),
    (3, 600),
    (4, 800),
    (5, 1000),
    (6, 1200),
    (7, 1400),
    (8, 1600),
    (9, 1800),
    (10, 2000),
    (12, 2400),
    (13, 3200),
    (14, 4000),
    (15, 4800),
    (16, 5600),
    (17, 6400),
    (18, 7200),
    (19, 8000),
    (20, 8800),
];

/// `DPI_F_SET` index (`config.ini`) to protocol level, recovered from the
/// vendor table at VA `0x618058`. Index 11 is skipped by the vendor app.
pub const DPI_F_TO_LEVEL: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
];

/// Convert a vendor `DPI_F_SET<n>` value to a protocol level.
pub fn level_for_f_index(index: u8) -> Option<u8> {
    DPI_F_TO_LEVEL.get(index as usize).copied()
}

/// Convert a protocol level to the vendor `DPI_F_SET<n>` value.
pub fn f_index_for_level(level: u8) -> Option<u8> {
    DPI_F_TO_LEVEL
        .iter()
        .position(|&l| l == level)
        .map(|i| i as u8)
}

pub const MIN_DPI: u16 = DPI_LEVELS[0].1;
pub const MAX_DPI: u16 = DPI_LEVELS[DPI_LEVELS.len() - 1].1;

/// DPI shown by the vendor app for a protocol level.
pub fn dpi_for_level(level: u8) -> Option<u16> {
    DPI_LEVELS
        .iter()
        .find(|(l, _)| *l == level)
        .map(|(_, dpi)| *dpi)
}

/// Largest supported DPI that is `<= dpi`, clamped to the table ends.
pub fn level_for_dpi(dpi: u16) -> Option<u8> {
    if DPI_LEVELS.is_empty() {
        return None;
    }
    if dpi < MIN_DPI {
        return Some(DPI_LEVELS[0].0);
    }
    let mut best = DPI_LEVELS[0];
    for &(level, value) in DPI_LEVELS {
        if value <= dpi {
            best = (level, value);
        } else {
            break;
        }
    }
    Some(best.0)
}

/// Level nearest to `dpi` (used to load values that are not exactly on the
/// vendor grid).
pub fn nearest_level_for_dpi(dpi: u16) -> Option<u8> {
    let mut best = DPI_LEVELS[0];
    let mut best_diff = u16::MAX;
    for &(level, value) in DPI_LEVELS {
        let diff = value.abs_diff(dpi);
        if diff < best_diff {
            best_diff = diff;
            best = (level, value);
        }
    }
    Some(best.0)
}

/// Borrowed description of everything transferred by one "Apply" click.
pub struct ApplyProfile<'a> {
    /// `(button index, action)` pairs, in the order the vendor app sends them.
    pub buttons: &'a [(u8, ButtonAction)],
    pub fire_ms: u16,
    pub active_stage: u8,
    /// `(stage index, protocol level)` for the four DPI stages.
    pub dpi: &'a [(u8, u8)],
    pub led: (LedMode, u8),
}

/// Build the full apply sequence in the exact order observed from the vendor
/// app: buttons, fire interval, commit, four DPI stages, LED.
pub fn apply_reports(profile: &ApplyProfile<'_>) -> Vec<Report> {
    let mut out = Vec::with_capacity(profile.buttons.len() + profile.dpi.len() + 3);
    for &(button, action) in profile.buttons {
        out.push(self::button(button, action));
    }
    out.push(fire_interval(profile.fire_ms));
    out.push(commit());
    for &(stage, level) in profile.dpi {
        out.push(dpi_stage(stage, level, profile.active_stage));
    }
    out.push(led(profile.led.0, profile.led.1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_helpers_expose_id_and_command() {
        let r = button(1, ButtonAction::Left);
        assert_eq!(r.id(), REPORT_ID);
        assert_eq!(r.command(), 0x10);
    }

    #[test]
    fn hex_dump_is_space_separated() {
        assert_eq!(commit().to_hex(), "07 11 00 00 00 00 00 00");
    }

    #[test]
    fn internal_codes_round_trip() {
        for action in ButtonAction::ALL {
            assert_eq!(ButtonAction::from_internal(action.internal()), Some(action));
        }
        assert_eq!(ButtonAction::from_internal(0x55), None);
    }

    #[test]
    fn led_modes_round_trip_through_config_index() {
        for mode in LedMode::ALL {
            assert_eq!(LedMode::from_index(mode.index()), Some(mode));
        }
        assert_eq!(LedMode::from_index(9), None);
    }

    #[test]
    fn brightness_is_capped() {
        assert_eq!(led(LedMode::Static, 200).as_bytes()[2], LED_MAX_BRIGHTNESS);
    }

    #[test]
    fn nearest_level_snaps_to_closest_grid_point() {
        assert_eq!(nearest_level_for_dpi(1250), Some(6));
        assert_eq!(nearest_level_for_dpi(1300), Some(6));
        assert_eq!(nearest_level_for_dpi(1350), Some(7));
        assert_eq!(nearest_level_for_dpi(10), Some(1));
        assert_eq!(nearest_level_for_dpi(20000), Some(20));
    }
}
