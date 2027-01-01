use std::process::Command;

#[cfg(windows)]
use std::cell::RefCell;

#[cfg(windows)]
use auto_launch::AutoLaunchBuilder;
#[cfg(windows)]
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub const ICON_PNG: &[u8] = include_bytes!("../assets/icons/icon.png");

#[cfg(windows)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Toggle,
    Show,
    Quit,
}

// ---------------------------------------------------------------------------
// Tray: tray-icon on Windows, StatusNotifierItem (ksni) on Linux. KDE shows
// SNI natively; GNOME needs the AppIndicator extension. When no tray host is
// present the app must not hide its window on close (see tray_available).

#[cfg(windows)]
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

#[cfg(windows)]
pub fn tray_available() -> bool {
    TRAY.with(|cell| cell.borrow().is_some())
}

#[cfg(windows)]
pub fn set_tray_tooltip(text: &str) {
    TRAY.with(|cell| {
        if let Some(tray) = cell.borrow().as_ref() {
            let _ = tray.set_tooltip(Some(text));
        }
    });
}

#[cfg(windows)]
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

#[cfg(target_os = "linux")]
mod linux_tray {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Mutex, OnceLock};

    use ksni::blocking::{Handle, TrayMethods};
    use ksni::menu::StandardItem;
    use ksni::{Icon, MenuItem, ToolTip};

    use super::{icon_rgba, TrayAction};

    pub static ONLINE: AtomicBool = AtomicBool::new(false);
    static HANDLE: OnceLock<Mutex<Option<Handle<LinuxTray>>>> = OnceLock::new();
    static EVENTS: OnceLock<Mutex<mpsc::Receiver<TrayAction>>> = OnceLock::new();

    pub struct LinuxTray {
        tx: mpsc::Sender<TrayAction>,
        tooltip: String,
    }

    impl ksni::Tray for LinuxTray {
        fn id(&self) -> String {
            "pc-power-monitor".into()
        }

        fn title(&self) -> String {
            "PC Power Monitor".into()
        }

        fn icon_name(&self) -> String {
            "pc-power-monitor".into()
        }

        fn icon_pixmap(&self) -> Vec<Icon> {
            // SNI pixmaps are ARGB32 in network byte order; the embedded PNG
            // is RGBA. Shipping the pixmap keeps the tray icon working even
            // when the app was not installed from a package.
            match icon_rgba() {
                Some((rgba, w, h)) => {
                    let mut argb = Vec::with_capacity(rgba.len());
                    for px in rgba.as_chunks::<4>().0 {
                        argb.extend_from_slice(&[px[3], px[0], px[1], px[2]]);
                    }
                    vec![Icon {
                        width: w as i32,
                        height: h as i32,
                        data: argb,
                    }]
                }
                None => Vec::new(),
            }
        }

        fn tool_tip(&self) -> ToolTip {
            ToolTip {
                title: self.tooltip.clone(),
                ..Default::default()
            }
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            let _ = self.tx.send(TrayAction::Toggle);
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            vec![
                StandardItem {
                    label: "Tampilkan".into(),
                    activate: Box::new(|tray: &mut Self| {
                        let _ = tray.tx.send(TrayAction::Show);
                    }),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "Keluar".into(),
                    activate: Box::new(|tray: &mut Self| {
                        let _ = tray.tx.send(TrayAction::Quit);
                    }),
                    ..Default::default()
                }
                .into(),
            ]
        }

        fn watcher_online(&self) {
            ONLINE.store(true, Ordering::SeqCst);
        }

        fn watcher_offline(&self, _reason: ksni::OfflineReason) -> bool {
            ONLINE.store(false, Ordering::SeqCst);
            // Keep the service alive so the icon appears when a tray host
            // starts later (e.g. autostart racing the desktop shell).
            true
        }
    }

    pub fn create() -> bool {
        let (tx, rx) = mpsc::channel();
        let tray = LinuxTray {
            tx,
            tooltip: "PC Power Monitor".into(),
        };
        // assume_sni_available: register as soon as a watcher appears
        // instead of failing when the shell is not up yet at login.
        match tray.assume_sni_available(true).spawn() {
            Ok(handle) => {
                let _ = EVENTS.set(Mutex::new(rx));
                let cell = HANDLE.get_or_init(|| Mutex::new(None));
                if let Ok(mut slot) = cell.lock() {
                    *slot = Some(handle);
                }
                // Registered; ONLINE flips via watcher_online once a host is
                // present. Returning ONLINE here would race the async watcher
                // and break autostart-hide at login.
                true
            }
            Err(_) => false,
        }
    }

    pub fn available() -> bool {
        ONLINE.load(Ordering::SeqCst)
    }

    pub fn set_tooltip(text: &str) {
        if let Some(cell) = HANDLE.get() {
            if let Ok(slot) = cell.lock() {
                if let Some(handle) = slot.as_ref() {
                    let text = text.to_string();
                    handle.update(move |tray: &mut LinuxTray| {
                        tray.tooltip = text;
                    });
                }
            }
        }
    }

    pub fn drain() -> Vec<TrayAction> {
        let mut out = Vec::new();
        if let Some(cell) = EVENTS.get() {
            if let Ok(rx) = cell.lock() {
                while let Ok(action) = rx.try_recv() {
                    out.push(action);
                }
            }
        }
        out
    }
}

#[cfg(target_os = "linux")]
pub fn create_tray() -> bool {
    linux_tray::create()
}

#[cfg(target_os = "linux")]
pub fn tray_available() -> bool {
    linux_tray::available()
}

#[cfg(target_os = "linux")]
pub fn set_tray_tooltip(text: &str) {
    linux_tray::set_tooltip(text);
}

#[cfg(target_os = "linux")]
pub fn drain_tray_events() -> Vec<TrayAction> {
    linux_tray::drain()
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn create_tray() -> bool {
    false
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn tray_available() -> bool {
    false
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn set_tray_tooltip(_text: &str) {}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn drain_tray_events() -> Vec<TrayAction> {
    Vec::new()
}

// ---------------------------------------------------------------------------
// Autostart

fn exe_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

#[cfg(windows)]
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

#[cfg(windows)]
pub fn autostart_enabled() -> bool {
    auto_launch()
        .map(|a| a.is_enabled().unwrap_or(false))
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> bool {
    let Some(a) = auto_launch() else {
        return false;
    };
    let _ = if enabled { a.enable() } else { a.disable() };
    a.is_enabled().unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn autostart_file() -> Option<std::path::PathBuf> {
    // XDG autostart: $XDG_CONFIG_HOME/autostart or ~/.config/autostart
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("autostart/pc-power-monitor.desktop"))
}

/// Quote one Exec argument per the Desktop Entry spec: escape `"`, `` ` ``,
/// `$`, `\` inside quotes and double `%` so it is not parsed as a field code.
#[cfg(target_os = "linux")]
fn desktop_exec_quote(arg: &str) -> String {
    let mut out = String::from("\"");
    for c in arg.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '`' => out.push_str("\\`"),
            '$' => out.push_str("\\$"),
            '\\' => out.push_str("\\\\"),
            '%' => out.push_str("%%"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(target_os = "linux")]
fn autostart_desktop_entry(exe: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=PC Power Monitor\n\
         Comment=Pantau daya PC dan perkiraan biaya listrik\n\
         Exec={} --autostart\n\
         Icon=pc-power-monitor\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        desktop_exec_quote(exe)
    )
}

#[cfg(target_os = "linux")]
pub fn autostart_enabled() -> bool {
    let Some(file) = autostart_file() else {
        return false;
    };
    match std::fs::read_to_string(&file) {
        Ok(text) => !text.lines().any(|l| l.trim() == "Hidden=true"),
        Err(_) => false,
    }
}

#[cfg(target_os = "linux")]
pub fn set_autostart(enabled: bool) -> bool {
    let Some(file) = autostart_file() else {
        return false;
    };
    if enabled {
        let exe = exe_path();
        if exe.is_empty() {
            return false;
        }
        if let Some(dir) = file.parent() {
            if std::fs::create_dir_all(dir).is_err() {
                return false;
            }
        }
        if std::fs::write(&file, autostart_desktop_entry(&exe)).is_err() {
            return false;
        }
    } else {
        let _ = std::fs::remove_file(&file);
    }
    autostart_enabled()
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn autostart_enabled() -> bool {
    false
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn set_autostart(_enabled: bool) -> bool {
    false
}

/// Remove legacy autostart entries from older app identifiers if present.
#[cfg(windows)]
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

#[cfg(target_os = "linux")]
pub fn cleanup_legacy_autostart() {
    // The auto-launch crate names its file after the app name; drop that
    // variant so only pc-power-monitor.desktop can exist.
    if let Some(file) = autostart_file() {
        if let Some(dir) = file.parent() {
            let _ = std::fs::remove_file(dir.join("PC Power Monitor.desktop"));
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn cleanup_legacy_autostart() {}

#[cfg(windows)]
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
#[cfg(windows)]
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

#[cfg(target_os = "linux")]
pub fn reconcile_autostart() {
    // Same heal as Windows: an existing entry pointing at a stale path
    // (binary moved, package path changed) is rewritten to this executable.
    if !autostart_enabled() {
        return;
    }
    let Some(file) = autostart_file() else {
        return;
    };
    let expected = format!("Exec={} --autostart", desktop_exec_quote(&exe_path()));
    let current = std::fs::read_to_string(&file).unwrap_or_default();
    if current.lines().any(|l| l.trim() == expected) {
        return;
    }
    let _ = set_autostart(true);
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn reconcile_autostart() {}

/// Launch the newly installed exe after this process exits.
#[cfg(windows)]
pub fn spawn_updated(exe: &str) -> bool {
    use std::os::windows::process::CommandExt;
    Command::new(exe)
        .arg("--wait-pid")
        .arg(std::process::id().to_string())
        .creation_flags(0x00000008) // DETACHED_PROCESS
        .spawn()
        .is_ok()
}

#[cfg(not(windows))]
pub fn spawn_updated(exe: &str) -> bool {
    Command::new(exe)
        .arg("--wait-pid")
        .arg(std::process::id().to_string())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}

/// Wait until the given process id exits (used by the freshly updated instance).
#[cfg(windows)]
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

#[cfg(target_os = "linux")]
pub fn wait_for_pid(pid: u32) {
    let proc_dir = format!("/proc/{pid}");
    for _ in 0..750 {
        if !std::path::Path::new(&proc_dir).exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn wait_for_pid(_pid: u32) {}

pub fn open_url(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(0x08000000)
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open")
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

/// Bring the existing window of the first instance to the front (called by a second instance).
#[cfg(windows)]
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

#[cfg(not(windows))]
pub fn bring_to_front() {
    // No portable way to raise another process's window on Wayland/X11
    // without extra tools; the single-instance guard still prevents a
    // duplicate, and the tray icon remains the way back in.
}

/// Whether the OS is currently in dark mode, when it can be determined.
/// Windows: AppsUseLightTheme registry value. Linux: GNOME color-scheme via
/// gsettings, then GTK_THEME, then the KDE color scheme name.
#[cfg(windows)]
pub fn system_dark() -> Option<bool> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let name: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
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

#[cfg(target_os = "linux")]
pub fn system_dark() -> Option<bool> {
    if let Ok(out) = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        if text.contains("prefer-dark") {
            return Some(true);
        }
        if text.contains("prefer-light") {
            return Some(false);
        }
        // GNOME "default" follows the GTK theme, checked below.
    }
    if let Ok(out) = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "gtk-theme"])
        .output()
    {
        if String::from_utf8_lossy(&out.stdout)
            .to_ascii_lowercase()
            .contains("dark")
        {
            return Some(true);
        }
    }
    if let Ok(gtk) = std::env::var("GTK_THEME") {
        if gtk.to_ascii_lowercase().contains("dark") {
            return Some(true);
        }
    }
    let kdeglobals =
        std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config/kdeglobals"));
    if let Some(path) = kdeglobals {
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                if let Some(scheme) = line.trim().strip_prefix("ColorScheme=") {
                    return Some(scheme.to_ascii_lowercase().contains("dark"));
                }
            }
        }
    }
    None
}

#[cfg(not(any(windows, target_os = "linux")))]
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

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn desktop_exec_quote_escapes_special_chars() {
        assert_eq!(
            desktop_exec_quote("/usr/bin/pc-power-monitor"),
            "\"/usr/bin/pc-power-monitor\""
        );
        assert_eq!(
            desktop_exec_quote("/home/a b/100%/x$y`z\"q\\w"),
            "\"/home/a b/100%%/x\\$y\\`z\\\"q\\\\w\""
        );
    }
}
