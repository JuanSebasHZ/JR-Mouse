//! Core (non-GUI) support for the JR CTMGJR-017 RGB gaming mouse.
//!
//! The crate is intentionally split from the GUI so that the protocol and
//! device layers can be unit-tested without opening a window or a HID handle.

pub mod device;
pub mod protocol;
pub mod settings;

pub use device::{DeviceInfo, HidDevice};
