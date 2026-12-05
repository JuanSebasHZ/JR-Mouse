use std::{io, os::windows::ffi::OsStrExt, path::Path};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::{
        RegCloseKey, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetKeyValueW,
        HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RRF_RT_REG_SZ,
    },
};

const KEY: *const u16 = windows_sys::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: *const u16 = windows_sys::w!("JRMouse");

fn command(path: &Path) -> Vec<u16> {
    "\"".encode_utf16()
        .chain(path.as_os_str().encode_wide())
        .chain("\" --startup\0".encode_utf16())
        .collect()
}

pub fn enabled() -> io::Result<bool> {
    let mut length = 0;
    // This reads only our own Run value. Windows still controls startup approval.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            NAME,
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut length,
        )
    };
    match status {
        ERROR_SUCCESS => Ok(true),
        ERROR_FILE_NOT_FOUND => Ok(false),
        error => Err(io::Error::from_raw_os_error(error as i32)),
    }
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let status = if enabled {
        let value = command(&std::env::current_exe()?);
        if value.len() > 260 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Windows Run command exceeds 260 characters",
            ));
        }
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                NAME,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        }
    } else {
        let mut key = std::ptr::null_mut();
        let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, KEY, 0, KEY_SET_VALUE, &mut key) };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let status = unsafe { RegDeleteValueW(key, NAME) };
        unsafe { RegCloseKey(key) };
        if status == ERROR_FILE_NOT_FOUND {
            ERROR_SUCCESS
        } else {
            status
        }
    };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_command_quotes_paths_and_requests_silent_mode() {
        assert_eq!(
            String::from_utf16(&command(Path::new(r"C:\Some Folder\jrmouse.exe"))).unwrap(),
            "\"C:\\Some Folder\\jrmouse.exe\" --startup\0"
        );
    }
}
