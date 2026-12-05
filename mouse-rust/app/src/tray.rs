//! The resident process owns only a Win32 notification icon and a message pump.
//! The editor is a separate invocation so that closing it unloads the renderer.
use std::{
    cell::Cell,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    process::{Child, Command},
    ptr::{null, null_mut},
    thread::{self, JoinHandle},
};

use jrmouse_core::{
    device::{HidDevice, Transport},
    settings::{Language, Settings},
};
use windows_sys::Win32::{
    Foundation::{
        GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, LRESULT, POINT, WAIT_FAILED,
        WPARAM,
    },
    System::{
        LibraryLoader::GetModuleHandleW,
        Threading::{CreateEventW, CreateMutexW, SetEvent, INFINITE},
    },
    UI::{
        Shell::{
            Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_ERROR, NIM_ADD,
            NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
        },
        WindowsAndMessaging::*,
    },
};

const CLASS: *const u16 = windows_sys::w!("JRMouse.Tray.30FA1701");
const CALLBACK: u32 = WM_APP + 1;
const OPEN: u32 = 1;
const EXIT: u32 = 2;
const PROFILE: u32 = 10;

#[derive(Clone, Copy)]
enum Action {
    Menu,
    Open,
    Exit,
    RestoreIcon,
}

thread_local! {
    static ACTION: Cell<Option<Action>> = const { Cell::new(None) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn put_text(buffer: &mut [u16], text: &str) {
    let limit = buffer.len() - 1;
    for (output, input) in buffer.iter_mut().take(limit).zip(text.encode_utf16()) {
        *output = input;
    }
}

fn mutex(name: *const u16) -> io::Result<Option<OwnedHandle>> {
    // A live handle retains the named object; no ownership wait is needed.
    let handle = unsafe { CreateMutexW(null(), 0, name) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    let exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    Ok((!exists).then_some(handle))
}

pub fn editor_guard() -> io::Result<Option<OwnedHandle>> {
    mutex(windows_sys::w!("Local\\JRMouse.Editor.30FA1701"))
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let action = match msg {
        CALLBACK => match lparam as u32 {
            WM_LBUTTONDBLCLK => Some(Action::Open),
            WM_RBUTTONUP | WM_CONTEXTMENU => Some(Action::Menu),
            _ => None,
        },
        WM_CLOSE => Some(Action::Exit),
        msg if msg != 0 && msg == TASKBAR_CREATED.get() => Some(Action::RestoreIcon),
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    };
    if action.is_some() {
        ACTION.set(action);
    }
    0
}

struct Tray(HWND, HICON);

impl Tray {
    fn new() -> io::Result<Self> {
        // Hidden top-level window receives both Shell callbacks and TaskbarCreated.
        unsafe {
            TASKBAR_CREATED.set(RegisterWindowMessageW(windows_sys::w!("TaskbarCreated")));
            let instance = GetModuleHandleW(null());
            let class = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: instance,
                lpszClassName: CLASS,
                ..std::mem::zeroed()
            };
            if RegisterClassW(&class) == 0 {
                return Err(io::Error::last_os_error());
            }
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                CLASS,
                null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return Err(io::Error::last_os_error());
            }
            let side = crate::app_icon::SIDE;
            let rgba = crate::app_icon::rgba();
            let mut bgra = [0; crate::app_icon::SIDE * crate::app_icon::SIDE * 4];
            let mut mask = [0; crate::app_icon::SIDE * crate::app_icon::SIDE / 8];
            for y in 0..side {
                for x in 0..side {
                    let src = (y * side + x) * 4;
                    let dst = ((side - 1 - y) * side + x) * 4;
                    bgra[dst..dst + 4].copy_from_slice(&[
                        rgba[src + 2],
                        rgba[src + 1],
                        rgba[src],
                        rgba[src + 3],
                    ]);
                    if rgba[src + 3] == 0 {
                        mask[((side - 1 - y) * side + x) / 8] |= 0x80 >> (x % 8);
                    }
                }
            }
            let icon = CreateIcon(
                instance,
                side as i32,
                side as i32,
                1,
                32,
                mask.as_ptr(),
                bgra.as_ptr(),
            );
            Ok(Self(hwnd, icon))
        }
    }

    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.0,
            uID: 1,
            ..unsafe { std::mem::zeroed() }
        }
    }

    fn add_icon(&self) -> bool {
        let mut data = self.data();
        data.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        data.uCallbackMessage = CALLBACK;
        data.hIcon = if self.1.is_null() {
            unsafe { LoadIconW(null_mut(), IDI_APPLICATION) }
        } else {
            self.1
        };
        put_text(&mut data.szTip, "JR Mouse");
        unsafe { Shell_NotifyIconW(NIM_ADD, &data) != 0 }
    }

    fn notify(&self, text: &str, error: bool) {
        let mut data = self.data();
        data.uFlags = NIF_INFO;
        if error {
            data.dwInfoFlags = NIIF_ERROR;
        }
        put_text(&mut data.szInfoTitle, "JR Mouse");
        put_text(&mut data.szInfo, text);
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
    }

    fn menu(&self, settings: &Settings, editing: bool, busy: bool) -> u32 {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return 0;
            }
            let add = |id, flags, text: &str| {
                AppendMenuW(menu, MF_STRING | flags, id as usize, wide(text).as_ptr())
            };
            let es = settings.language == Language::Es;
            add(
                OPEN,
                if busy { MF_GRAYED } else { 0 },
                if es {
                    "Abrir JR Mouse"
                } else {
                    "Open JR Mouse"
                },
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            let label = match (es, editing) {
                (true, true) => "Cierra la ventana para cambiar el perfil",
                (false, true) => "Close the window to change profile",
                (true, false) => "Cambiar perfil",
                (false, false) => "Switch profile",
            };
            add(0, MF_GRAYED, label);
            for (index, profile) in settings.profiles.iter().enumerate() {
                let mut flags = if index == settings.active_profile {
                    MF_CHECKED
                } else {
                    0
                };
                if editing || busy {
                    flags |= MF_GRAYED;
                }
                let name: String = profile
                    .name
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(40)
                    .collect();
                add(
                    PROFILE + index as u32,
                    flags,
                    &format!("{}  {}", index + 1, name.replace('&', "&&")),
                );
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            add(EXIT, 0, if es { "Salir" } else { "Exit" });
            let mut cursor = POINT { x: 0, y: 0 };
            GetCursorPos(&mut cursor);
            SetForegroundWindow(self.0);
            let command = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                cursor.x,
                cursor.y,
                0,
                self.0,
                null(),
            );
            PostMessageW(self.0, WM_NULL, 0, 0);
            DestroyMenu(menu);
            command as u32
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data());
            DestroyWindow(self.0);
            if !self.1.is_null() {
                DestroyIcon(self.1);
            }
        }
    }
}

fn editor_window(pid: u32) -> HWND {
    extern "system" fn visit(hwnd: HWND, data: LPARAM) -> i32 {
        let (target, found) = unsafe { &mut *(data as *mut (u32, HWND)) };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        let mut title = [0_u16; 16];
        if pid == *target
            && unsafe { GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32) } == 8
            && title[..8].iter().copied().eq("JR Mouse".encode_utf16())
        {
            *found = hwnd;
            return 0;
        }
        1
    }
    let mut data = (pid, null_mut());
    unsafe { EnumWindows(Some(visit), (&mut data as *mut (u32, HWND)) as LPARAM) };
    data.1
}

fn open_editor(editor: &mut Option<Child>) -> io::Result<()> {
    if let Some(child) = editor {
        if child.try_wait()?.is_some() {
            *editor = None;
        }
    }
    if let Some(child) = editor {
        let hwnd = editor_window(child.id());
        if !hwnd.is_null() {
            unsafe {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
            }
        }
    } else {
        *editor = Some(
            Command::new(std::env::current_exe()?)
                .arg("--editor")
                .spawn()?,
        );
    }
    Ok(())
}

fn apply_profile(mut settings: Settings, index: usize) -> Result<(), String> {
    settings.active_profile = index;
    let mut device = HidDevice::open_first().map_err(|error| error.to_string())?;
    // Use the same known read-only handshake as the editor before sending.
    let _ = device.get_feature();
    let mut log = Vec::new();
    if !crate::connection::send(&mut device, &settings.active().reports(), &mut log) {
        return Err(log.pop().unwrap_or_default());
    }
    settings
        .save(&Settings::default_path())
        .map_err(|error| error.to_string())
}

pub fn run(open: bool) -> io::Result<()> {
    // Create the auto-reset event first so a duplicate can signal immediately,
    // including while the resident is still creating its window.
    let event = unsafe {
        CreateEventW(
            null(),
            0,
            0,
            windows_sys::w!("Local\\JRMouse.Open.30FA1701"),
        )
    };
    if event.is_null() {
        return Err(io::Error::last_os_error());
    }
    let event = unsafe { OwnedHandle::from_raw_handle(event) };
    let Some(_instance) = mutex(windows_sys::w!("Local\\JRMouse.Tray.30FA1701"))? else {
        if open {
            unsafe {
                let window = FindWindowW(CLASS, null());
                let mut pid = 0;
                if !window.is_null() && GetWindowThreadProcessId(window, &mut pid) != 0 {
                    AllowSetForegroundWindow(pid);
                }
                if SetEvent(event.as_raw_handle()) == 0 {
                    return Err(io::Error::last_os_error());
                }
            }
        }
        return Ok(());
    };
    let tray = Tray::new()?;
    // Explorer may still be starting at sign-in. TaskbarCreated re-adds the
    // icon when Windows announces the taskbar, with no retry timer.
    tray.add_icon();
    let mut editor = None;
    let mut worker: Option<JoinHandle<Result<(), String>>> = None;
    let mut quitting = false;
    if open {
        open_editor(&mut editor)?;
    }

    loop {
        let mut handles: [HANDLE; 3] = [event.as_raw_handle(), null_mut(), null_mut()];
        let mut count = 1;
        if let Some(child) = &editor {
            handles[count] = child.as_raw_handle();
            count += 1;
        }
        if let Some(task) = &worker {
            handles[count] = task.as_raw_handle();
            count += 1;
        }
        let ready = unsafe {
            MsgWaitForMultipleObjectsEx(
                count as u32,
                handles.as_ptr(),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            )
        };
        if ready == WAIT_FAILED {
            return Err(io::Error::last_os_error());
        }
        if ready == 0 && !quitting && worker.is_none() {
            if let Err(error) = open_editor(&mut editor) {
                tray.notify(&error.to_string(), true);
            }
        }
        if ready == 1 && count > 1 {
            if let Some(mut child) = editor.take() {
                let success = child.wait()?.success();
                if quitting
                    || (success
                        && !Settings::load_or_default(&Settings::default_path()).keep_in_tray)
                {
                    break;
                }
                if !success {
                    tray.notify("No se pudo abrir el editor / Could not open editor", true);
                }
            } else if let Some(task) = worker.take() {
                match task.join() {
                    Ok(Ok(())) => tray.notify("Perfil aplicado / Profile applied", false),
                    Ok(Err(error)) => tray.notify(&error, true),
                    Err(_) => tray.notify("Error de perfil / Profile error", true),
                }
                if quitting {
                    break;
                }
            }
        }
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        loop {
            let queued = unsafe { PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) } != 0;
            if queued {
                if msg.message == WM_QUIT {
                    return Ok(());
                }
                unsafe {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            let action = ACTION.take();
            if !queued && action.is_none() {
                break;
            }
            let command = match action {
                Some(Action::RestoreIcon) => {
                    tray.add_icon();
                    0
                }
                Some(Action::Menu) => tray.menu(
                    &Settings::load_or_default(&Settings::default_path()),
                    editor.is_some(),
                    worker.is_some(),
                ),
                Some(Action::Open) => OPEN,
                Some(Action::Exit) => EXIT,
                None => 0,
            };
            match command {
                OPEN if !quitting && worker.is_none() => {
                    if let Err(error) = open_editor(&mut editor) {
                        tray.notify(&error.to_string(), true);
                    }
                }
                EXIT if editor.is_some() => {
                    let hwnd = editor_window(editor.as_ref().unwrap().id());
                    if !hwnd.is_null() && unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) } != 0 {
                        quitting = true;
                    }
                }
                EXIT if worker.is_some() => quitting = true,
                EXIT => return Ok(()),
                PROFILE..=13 if editor.is_none() && worker.is_none() => {
                    let settings = Settings::load_or_default(&Settings::default_path());
                    match thread::Builder::new()
                        .name("jr-profile".into())
                        .spawn(move || apply_profile(settings, (command - PROFILE) as usize))
                    {
                        Ok(task) => worker = Some(task),
                        Err(error) => tray.notify(&error.to_string(), true),
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}
