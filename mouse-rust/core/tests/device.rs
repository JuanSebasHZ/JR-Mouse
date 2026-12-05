use jrmouse_core::device;

#[test]
fn filters_out_every_non_target_hid_interface() {
    let target = r"\\?\hid#vid_30fa&pid_1701&mi_01&col04#7&7980939&0&0003#{4d1e55b2-f16f-11cf-88cb-001111000030}";
    assert!(device::is_target_path(target));

    let mouse_interface =
        r"\\?\hid#vid_30fa&pid_1701&mi_00#7&1a2b3c&0&0000#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}";
    assert!(!device::is_target_path(mouse_interface));

    let other_vendor =
        r"\\?\hid#vid_1234&pid_5678&mi_01&col04#7&1&0&0003#{4d1e55b2-f16f-11cf-88cb-001111000030}";
    assert!(!device::is_target_path(other_vendor));

    assert!(!device::is_target_path(""));
}

#[test]
fn target_path_filter_is_case_insensitive() {
    let upper = r"\\?\HID#VID_30FA&PID_1701&MI_01&COL04#7&7980939&0&0003#{4D1E55B2-F16F-11CF-88CB-001111000030}";
    assert!(device::is_target_path(upper));
}
