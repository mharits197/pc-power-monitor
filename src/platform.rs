use std::{cell::RefCell, process::Command};

use auto_launch::AutoLaunchBuilder;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub const ICON_PNG: &[u8] = include_bytes!("../assets/icons/icon.png");

// tray-icon is !Send (Rc/RefCell inside); all tray access stays on the main thread.
thread_local! {
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}

/// Decode the embedded PNG icon to RGBA pixels.
pub fn icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(ICON_PNG);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => bytes
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => bytes
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => bytes.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        _ => return None,
    };
    Some((rgba, info.width, info.height))
}

/// Create the tray icon. Must be called on the main thread before the winit event loop starts.
pub fn create_tray() -> bool {
    let Some((rgba, w, h)) = icon_rgba() else {
        return false;
    };
    let Ok(icon) = Icon::from_rgba(rgba, w, h) else {
        return false;
    };
    let show = MenuItem::with_id("show", "Tampilkan", true, None);
    let quit = MenuItem::with_id("quit", "Keluar", true, None);
    let sep = PredefinedMenuItem::separator();
    let Ok(menu) = Menu::with_items(&[&show, &sep, &quit]) else {
        return false;
    };
    let tray = TrayIconBuilder::new()
        .with_tooltip("PC Power Monitor")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build();
    match tray {
        Ok(t) => {
            TRAY.with(|cell| *cell.borrow_mut() = Some(t));
            true
        }
        Err(_) => false,
    }
}

pub fn set_tray_tooltip(text: &str) {
    TRAY.with(|cell| {
        if let Some(tray) = cell.borrow().as_ref() {
            let _ = tray.set_tooltip(Some(text));
        }
    });
}

pub fn drain_tray_events() -> Vec<TrayAction> {
    let mut out = Vec::new();
    while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
        if let tray_icon::TrayIconEvent::Click {
            button: tray_icon::MouseButton::Left,
            button_state: tray_icon::MouseButtonState::Up,
            ..
        } = ev
        {
            out.push(TrayAction::Toggle);
        }
    }
    while let Ok(ev) = MenuEvent::receiver().try_recv() {
        match ev.id.0.as_str() {
            "show" => out.push(TrayAction::Show),
            "quit" => out.push(TrayAction::Quit),
            _ => {}
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Toggle,
    Show,
    Quit,
}

fn exe_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn auto_launch() -> Option<auto_launch::AutoLaunch> {
    let exe = exe_path();
    if exe.is_empty() {
        return None;
    }
    AutoLaunchBuilder::new()
        .set_app_name("PC Power Monitor")
        .set_app_path(&exe)
        .set_args(&["--autostart"])
        .build()
        .ok()
}

pub fn autostart_enabled() -> bool {
    auto_launch()
        .map(|a| a.is_enabled().unwrap_or(false))
        .unwrap_or(false)
}

pub fn set_autostart(enabled: bool) -> bool {
    let Some(a) = auto_launch() else {
        return false;
    };
    let _ = if enabled { a.enable() } else { a.disable() };
    a.is_enabled().unwrap_or(false)
}

/// Remove legacy autostart entries from older app identifiers if present.
pub fn cleanup_legacy_autostart() {
    use std::os::windows::process::CommandExt;
    for name in ["com.harit.pcpower", "electron.app.PC Power Monitor"] {
        let _ = Command::new("reg")
            .args([
                "delete",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                name,
                "/f",
            ])
            .creation_flags(0x08000000)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

fn run_value() -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let name: Vec<u16> = "PC Power Monitor\0".encode_utf16().collect();
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut _,
            &mut size,
        )
    };
    if rc != 0 {
        return None;
    }
    let len = (size as usize / 2).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// If autostart is registered, rewrite it so it points at this executable.
/// Heals stale paths after the exe is moved or replaced by a newer version.
/// An entry that already matches the current exe is left untouched (so a
/// deliberate disable in Task Manager stays respected).
pub fn reconcile_autostart() {
    let Some(existing) = run_value() else {
        return;
    };
    let expected = format!("\"{}\" --autostart", exe_path());
    if existing.trim().eq_ignore_ascii_case(&expected) {
        return;
    }
    if let Some(a) = auto_launch() {
        let _ = a.enable();
    }
}

/// Launch the newly installed exe after this process exits.
pub fn spawn_updated(exe: &str) -> bool {
    use std::os::windows::process::CommandExt;
    Command::new(exe)
        .arg("--wait-pid")
        .arg(std::process::id().to_string())
        .creation_flags(0x00000008) // DETACHED_PROCESS
        .spawn()
        .is_ok()
}

/// Wait until the given process id exits (used by the freshly updated instance).
pub fn wait_for_pid(pid: u32) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};
    unsafe {
        let h = OpenProcess(0x00100000, 0, pid);
        if !h.is_null() {
            WaitForSingleObject(h, 15000);
            CloseHandle(h);
        }
    }
}

pub fn open_url(url: &str) {
    use std::os::windows::process::CommandExt;
    if !url.starts_with("https://") {
        return;
    }
    let _ = Command::new("cmd")
        .args(["/C", "start", "", url])
        .creation_flags(0x08000000)
        .spawn();
}

/// Bring the existing window of the first instance to the front (called by a second instance).
pub fn bring_to_front() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    let mut title: Vec<u16> = "PC Power Monitor".encode_utf16().collect();
    title.push(0);
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
}

/// Whether the OS is currently in dark mode, when it can be determined.
/// Windows: AppsUseLightTheme registry value.
#[cfg(windows)]
pub fn system_dark() -> Option<bool> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let subkey: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let name: Vec<u16> = "AppsUseLightTheme".encode_utf16().chain(Some(0)).collect();
    let mut value: u32 = 1;
    let mut size = 4u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            &mut value as *mut u32 as *mut _,
            &mut size,
        )
    };
    (rc == 0).then_some(value == 0)
}

#[cfg(not(windows))]
pub fn system_dark() -> Option<bool> {
    None
}

/// Resolve a stored theme mode ("system" | "light" | "dark") to dark or not.
/// Unknown system preference falls back to light (the original look).
pub fn resolve_dark(mode: &str) -> bool {
    match mode {
        "dark" => true,
        "light" => false,
        _ => system_dark().unwrap_or(false),
    }
}
