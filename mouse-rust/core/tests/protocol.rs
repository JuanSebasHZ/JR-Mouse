//! Behavioural tests for the JR CTMGJR-017 HID protocol.
//!
//! Every expected byte sequence below was observed from the original vendor
//! application with Frida (see `reverse-engineering/frida-capture.log`) or
//! derived from its decompiled logic (see `PROTOCOL.md`).

use jrmouse_core::protocol::{self, ButtonAction, LedMode, Report, REPORT_ID, REPORT_LEN};

#[test]
fn report_is_eight_bytes_with_report_id_seven() {
    let r = Report::handshake();
    let bytes = r.as_bytes();
    assert_eq!(bytes.len(), REPORT_LEN);
    assert_eq!(bytes[0], REPORT_ID);
}

#[test]
fn handshake_matches_observed_get_request() {
    // Observed GET: 07 00 80 06 53 2c 02 1f
    assert_eq!(
        Report::handshake().as_bytes(),
        &[0x07, 0x00, 0x80, 0x06, 0x53, 0x2c, 0x02, 0x1f]
    );
}

#[test]
fn button_left_is_pass_through() {
    // Observed: 07 10 01 01 ...
    assert_eq!(
        protocol::button(1, ButtonAction::Left).as_bytes(),
        &[0x07, 0x10, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn button_dpi_loop_encoded_as_0x0b() {
    // Observed: 07 10 08 0b ... (K6 assigned DPI loop on button 8)
    assert_eq!(
        protocol::button(8, ButtonAction::DpiLoop).as_bytes(),
        &[0x07, 0x10, 0x08, 0x0b, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn button_dpi_plus_encoded_as_0x0c() {
    // Observed: 07 10 06 0c ... (K7 assigned DPI plus on button 6)
    assert_eq!(
        protocol::button(6, ButtonAction::DpiPlus).as_bytes(),
        &[0x07, 0x10, 0x06, 0x0c, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn every_button_action_round_trips_through_its_hid_code() {
    let cases = [
        (ButtonAction::Left, 0x01),
        (ButtonAction::Middle, 0x02),
        (ButtonAction::Right, 0x03),
        (ButtonAction::Back, 0x04),
        (ButtonAction::Forward, 0x05),
        (ButtonAction::Boss, 0x08),
        (ButtonAction::Fire, 0x09),
        (ButtonAction::DpiMinus, 0x0a),
        (ButtonAction::DpiLoop, 0x0b),
        (ButtonAction::DpiPlus, 0x0c),
    ];
    for (action, hid) in cases {
        let r = protocol::button(2, action);
        assert_eq!(r.as_bytes()[2], 0x02);
        assert_eq!(r.as_bytes()[3], hid, "wrong HID code for {action:?}");
    }
}

#[test]
fn fire_interval_50ms_matches_observed_report() {
    // Observed: 07 12 00 03 ... (FIRE_TIME=50 -> 50>>4 = 3)
    assert_eq!(
        protocol::fire_interval(50).as_bytes(),
        &[0x07, 0x12, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn fire_interval_is_clamped_to_the_supported_range() {
    assert_eq!(protocol::fire_interval(0).as_bytes()[3], 0);
    assert_eq!(protocol::fire_interval(250).as_bytes()[3], 15);
}

#[test]
fn commit_report_matches_observed_sequence_step() {
    // Observed between the fire interval and the DPI stages: 07 11 00 00 ...
    assert_eq!(
        protocol::commit().as_bytes(),
        &[0x07, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn dpi_stage_bytes_match_all_four_observed_reports() {
    // Observed: 07 09 00 68 / 07 09 00 c9 / 07 09 00 fa / 07 09 40 2b
    let observed = [
        (0u8, 6u8, 0u8, [0x07, 0x09, 0x00, 0x68, 0, 0, 0, 0]),
        (1, 12, 0, [0x07, 0x09, 0x00, 0xc9, 0, 0, 0, 0]),
        (2, 15, 0, [0x07, 0x09, 0x00, 0xfa, 0, 0, 0, 0]),
        (3, 18, 0, [0x07, 0x09, 0x40, 0x2b, 0, 0, 0, 0]),
    ];
    for (stage, level, active, expected) in observed {
        assert_eq!(
            protocol::dpi_stage(stage, level, active).as_bytes(),
            &expected,
            "stage {stage} level {level}"
        );
    }
}

#[test]
fn dpi_stage_uses_active_stage_in_low_bits_of_second_byte() {
    assert_eq!(protocol::dpi_stage(0, 6, 2).as_bytes()[2], 0x02);
    assert_eq!(protocol::dpi_stage(0, 18, 2).as_bytes()[2], 0x42);
}

#[test]
fn dpi_levels_map_to_the_values_displayed_by_the_vendor_app() {
    // Recovered from the vendor table at VA 0x445f00.
    assert_eq!(protocol::dpi_for_level(6), Some(1200));
    assert_eq!(protocol::dpi_for_level(12), Some(2400));
    assert_eq!(protocol::dpi_for_level(15), Some(4800));
    assert_eq!(protocol::dpi_for_level(18), Some(7200));
    assert_eq!(protocol::dpi_for_level(3), Some(600));
    assert_eq!(protocol::dpi_for_level(4), Some(800));
    assert_eq!(protocol::dpi_for_level(10), Some(2000));
    assert_eq!(protocol::dpi_for_level(20), Some(8800));
    assert_eq!(protocol::dpi_for_level(11), None);
}

#[test]
fn dpi_values_map_back_to_a_protocol_level() {
    assert_eq!(protocol::level_for_dpi(1200), Some(6));
    assert_eq!(protocol::level_for_dpi(2400), Some(12));
    assert_eq!(protocol::level_for_dpi(4800), Some(15));
    assert_eq!(protocol::level_for_dpi(7200), Some(18));
    assert_eq!(protocol::level_for_dpi(400), Some(2));
    // Not every number is reachable: snap down to the nearest supported value.
    assert_eq!(protocol::level_for_dpi(1300), Some(6));
    assert_eq!(protocol::level_for_dpi(100), Some(1));
    assert_eq!(protocol::level_for_dpi(9000), Some(20));
}

#[test]
fn dpi_value_table_is_strictly_increasing_and_covers_the_slider_range() {
    let table = protocol::DPI_LEVELS;
    assert!(table.windows(2).all(|w| w[1].0 > w[0].0 && w[1].1 > w[0].1));
    assert_eq!(table.first().unwrap().1, 200);
    assert_eq!(table.last().unwrap().1, 8800);
}

#[test]
fn led_modes_encode_as_observed() {
    // Static mode was observed as 07 13 7f 16, slow as 07 13 7f 10.
    assert_eq!(
        protocol::led(LedMode::Static, 0x7f).as_bytes(),
        &[0x07, 0x13, 0x7f, 0x16, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(
        protocol::led(LedMode::Slow, 0x7f).as_bytes(),
        &[0x07, 0x13, 0x7f, 0x10, 0x00, 0x00, 0x00, 0x00]
    );
    assert_eq!(protocol::led(LedMode::Fast, 0x7f).as_bytes()[3], 0x13);
    assert_eq!(protocol::led(LedMode::Off, 0x7f).as_bytes()[3], 0x17);
}

#[test]
fn apply_sequence_uses_the_same_order_as_the_original() {
    let profile = protocol::ApplyProfile {
        buttons: &[(1, ButtonAction::Left)],
        fire_ms: 50,
        active_stage: 0,
        dpi: &[(0, 6), (1, 12), (2, 15), (3, 18)],
        led: (LedMode::Slow, 0x7f),
    };
    let reports: Vec<[u8; 8]> = protocol::apply_reports(&profile)
        .into_iter()
        .map(|r| *r.as_bytes())
        .collect();
    let commands: Vec<u8> = reports.iter().map(|r| r[1]).collect();
    assert_eq!(
        commands,
        vec![0x10, 0x12, 0x11, 0x09, 0x09, 0x09, 0x09, 0x13]
    );
}
