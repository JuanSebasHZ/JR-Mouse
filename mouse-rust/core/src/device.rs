//! HID device discovery and transport for the JR CTMGJR-017.
//!
//! The vendor app enumerates every HID interface and then filters nothing, so
//! it can touch unrelated devices. This implementation deliberately targets a
//! single interface:
//!
//! * VID `0x30FA`, PID `0x1701`
//! * interface `MI_01`, collection `COL04`
//! * HID usage page/collection that exposes the 8-byte feature report 0x07

use crate::protocol::{Report, REPORT_LEN};

pub const VENDOR_ID: u16 = 0x30FA;
pub const PRODUCT_ID: u16 = 0x1701;
const PRODUCT_NAME: &str = "JR CTMGJR-017 RGB gaming mouse";

/// Where a report goes. Implemented by the real HID handle and by the
/// in-memory mock used when no mouse is attached.
pub trait Transport {
    fn set_feature(&mut self, report: &Report) -> Result<()>;
    fn get_feature(&mut self) -> Result<Report>;
    fn is_connected(&self) -> bool;
}

/// Interprets a Windows device interface path.
///
/// Accepts only the configuration collection of this exact device. The match
/// is case-insensitive because Windows may report either case.
pub fn is_target_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.contains("vid_30fa")
        && lower.contains("pid_1701")
        && lower.contains("mi_01")
        && lower.contains("col04")
}

#[derive(Debug)]
pub enum DeviceError {
    NotFound,
    Io(std::io::Error),
    FeatureReport(&'static str),
    UnsupportedPlatform,
}

impl core::fmt::Display for DeviceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DeviceError::NotFound => write!(f, "mouse not found"),
            DeviceError::Io(e) => write!(f, "windows error: {e}"),
            DeviceError::FeatureReport(what) => write!(f, "feature report failed: {what}"),
            DeviceError::UnsupportedPlatform => write!(f, "only Windows is supported"),
        }
    }
}

impl std::error::Error for DeviceError {}

impl From<std::io::Error> for DeviceError {
    fn from(value: std::io::Error) -> Self {
        DeviceError::Io(value)
    }
}

pub type Result<T> = core::result::Result<T, DeviceError>;

/// Public description of a discovered interface.
#[derive(Clone, Debug)]
pub struct DeviceInfo {
    pub path: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub version: u16,
    pub product: String,
    pub manufacturer: String,
}

impl DeviceInfo {
    pub fn display_name(&self) -> String {
        if self.product.is_empty() {
            PRODUCT_NAME.to_string()
        } else {
            self.product.clone()
        }
    }
}

/// Always-failing/simulating transport used when no mouse is available.
#[derive(Debug, Default)]
pub struct MockTransport {
    pub log: Vec<Report>,
}

impl MockTransport {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Transport for MockTransport {
    fn set_feature(&mut self, report: &Report) -> Result<()> {
        self.log.push(*report);
        Ok(())
    }

    fn get_feature(&mut self) -> Result<Report> {
        Ok(Report::handshake())
    }

    fn is_connected(&self) -> bool {
        false
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr::{null, null_mut};

    use windows_sys::core::GUID;
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
        SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
        SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid, HidD_GetManufacturerString,
        HidD_GetProductString, HidD_SetFeature, HIDD_ATTRIBUTES,
    };
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    fn last_error(context: &'static str) -> DeviceError {
        let code = unsafe { GetLastError() };
        if code == 0 {
            DeviceError::FeatureReport(context)
        } else {
            DeviceError::Io(std::io::Error::from_raw_os_error(code as i32))
        }
    }

    const fn zero_guid() -> GUID {
        GUID {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        }
    }

    fn wide(path: &str) -> Vec<u16> {
        path.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Read a NUL-terminated UTF-16 buffer of `len` units.
    fn wide_string_from(buf: &[u16]) -> String {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end]).trim().to_string()
    }

    fn hid_string(handle: windows_sys::Win32::Foundation::HANDLE, product: bool) -> String {
        let mut buf = [0u16; 128];
        let ok = unsafe {
            if product {
                HidD_GetProductString(
                    handle,
                    buf.as_mut_ptr() as *mut c_void,
                    (buf.len() * 2) as u32,
                )
            } else {
                HidD_GetManufacturerString(
                    handle,
                    buf.as_mut_ptr() as *mut c_void,
                    (buf.len() * 2) as u32,
                )
            }
        };
        if ok == 0 {
            String::new()
        } else {
            wide_string_from(&buf)
        }
    }

    fn open_handle(path: &str) -> Result<windows_sys::Win32::Foundation::HANDLE> {
        let path_w = wide(path);
        let handle = unsafe {
            CreateFileW(
                path_w.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            Err(last_error("CreateFileW"))
        } else {
            Ok(handle)
        }
    }

    fn attributes(handle: windows_sys::Win32::Foundation::HANDLE) -> Option<HIDD_ATTRIBUTES> {
        let mut attrs = HIDD_ATTRIBUTES {
            Size: size_of::<HIDD_ATTRIBUTES>() as u32,
            VendorID: 0,
            ProductID: 0,
            VersionNumber: 0,
        };
        let ok = unsafe { HidD_GetAttributes(handle, &mut attrs) };
        (ok != 0).then_some(attrs)
    }

    /// Enumerate the HID class and return every interface path (unfiltered).
    fn enumerate_paths() -> Result<Vec<String>> {
        let mut guid = zero_guid();
        unsafe { HidD_GetHidGuid(&mut guid) };

        let set = unsafe {
            SetupDiGetClassDevsW(
                &guid,
                null(),
                null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            )
        };
        // HDEVINFO is an isize; SetupAPI uses -1 (INVALID_HANDLE_VALUE) on
        // failure and 0 in some driver paths.
        if set == -1 || set == 0 {
            return Err(last_error("SetupDiGetClassDevsW"));
        }

        let mut paths = Vec::new();
        let mut index = 0u32;
        loop {
            let mut iface = SP_DEVICE_INTERFACE_DATA {
                cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                InterfaceClassGuid: zero_guid(),
                Flags: 0,
                Reserved: 0,
            };
            let ok = unsafe { SetupDiEnumDeviceInterfaces(set, null(), &guid, index, &mut iface) };
            if ok == 0 {
                break;
            }
            index += 1;

            let mut required = 0u32;
            unsafe {
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    null_mut(),
                    0,
                    &mut required,
                    null_mut(),
                );
            }
            if required == 0 {
                continue;
            }

            // The detail struct is variable length; cbSize is only the header.
            let mut buffer = vec![0u8; required as usize];
            let detail = buffer.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            unsafe {
                (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            }
            let ok = unsafe {
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &iface,
                    detail,
                    required,
                    null_mut(),
                    null_mut(),
                )
            };
            if ok == 0 {
                continue;
            }

            let units = (required as usize - 4) / 2;
            let raw =
                unsafe { std::slice::from_raw_parts(buffer.as_ptr().add(4) as *const u16, units) };
            let end = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
            paths.push(String::from_utf16_lossy(&raw[..end]));
        }

        unsafe { SetupDiDestroyDeviceInfoList(set) };
        Ok(paths)
    }

    pub fn discover() -> Result<Vec<DeviceInfo>> {
        let mut found = Vec::new();
        for path in enumerate_paths()? {
            if !is_target_path(&path) {
                continue;
            }
            let handle = match open_handle(&path) {
                Ok(h) => h,
                Err(_) => continue,
            };
            if let Some(attrs) = attributes(handle) {
                if attrs.VendorID == VENDOR_ID && attrs.ProductID == PRODUCT_ID {
                    found.push(DeviceInfo {
                        path: path.clone(),
                        vendor_id: attrs.VendorID,
                        product_id: attrs.ProductID,
                        version: attrs.VersionNumber,
                        product: hid_string(handle, true),
                        manufacturer: hid_string(handle, false),
                    });
                }
            }
            unsafe { CloseHandle(handle) };
        }
        Ok(found)
    }

    pub struct HidDevice {
        handle: windows_sys::Win32::Foundation::HANDLE,
        info: DeviceInfo,
    }

    impl HidDevice {
        pub fn open(path: &str) -> Result<Self> {
            let handle = open_handle(path)?;
            let attrs =
                attributes(handle).ok_or(DeviceError::FeatureReport("HidD_GetAttributes"))?;
            if attrs.VendorID != VENDOR_ID || attrs.ProductID != PRODUCT_ID {
                unsafe { CloseHandle(handle) };
                return Err(DeviceError::NotFound);
            }
            let info = DeviceInfo {
                path: path.to_string(),
                vendor_id: attrs.VendorID,
                product_id: attrs.ProductID,
                version: attrs.VersionNumber,
                product: hid_string(handle, true),
                manufacturer: hid_string(handle, false),
            };
            Ok(Self { handle, info })
        }

        /// Find and open the first matching interface.
        pub fn open_first() -> Result<Self> {
            let devices = discover()?;
            let first = devices.into_iter().next().ok_or(DeviceError::NotFound)?;
            Self::open(&first.path)
        }

        pub fn info(&self) -> &DeviceInfo {
            &self.info
        }
    }

    impl Drop for HidDevice {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.handle) };
        }
    }

    impl Transport for HidDevice {
        fn set_feature(&mut self, report: &Report) -> Result<()> {
            let ok = unsafe {
                HidD_SetFeature(
                    self.handle,
                    report.as_bytes().as_ptr() as *const c_void,
                    REPORT_LEN as u32,
                )
            };
            if ok == 0 {
                Err(last_error("HidD_SetFeature"))
            } else {
                Ok(())
            }
        }

        fn get_feature(&mut self) -> Result<Report> {
            let mut buf = [0u8; REPORT_LEN];
            buf[0] = crate::protocol::REPORT_ID;
            let ok = unsafe {
                HidD_GetFeature(
                    self.handle,
                    buf.as_mut_ptr() as *mut c_void,
                    REPORT_LEN as u32,
                )
            };
            if ok == 0 {
                Err(last_error("HidD_GetFeature"))
            } else {
                Ok(Report::new(buf))
            }
        }

        fn is_connected(&self) -> bool {
            true
        }
    }
}

#[cfg(windows)]
pub use platform::{discover, HidDevice};

#[cfg(not(windows))]
pub fn discover() -> Result<Vec<DeviceInfo>> {
    Err(DeviceError::UnsupportedPlatform)
}

#[cfg(not(windows))]
pub struct HidDevice;

#[cfg(not(windows))]
impl HidDevice {
    pub fn open_first() -> Result<Self> {
        Err(DeviceError::UnsupportedPlatform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_transport_records_reports() {
        let mut mock = MockTransport::new();
        mock.set_feature(&crate::protocol::commit()).unwrap();
        assert_eq!(mock.log, vec![crate::protocol::commit()]);
        assert!(!mock.is_connected());
    }
}
