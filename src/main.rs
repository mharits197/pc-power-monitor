#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod calc;
mod changelog;
mod lhm;
mod platform;
mod sensors;
mod state;
mod store;
mod ui;
mod update;

use std::sync::{mpsc, Arc, Mutex};

use iced::{window, Size};

/// Windows release builds use the GUI subsystem (no console), so `--help`
/// and `--version` must attach to the parent terminal to print anything.
#[cfg(windows)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_console() {}

fn main() -> iced::Result {
    let mut autostart_arg = false;
    let mut wait_pid: Option<u32> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--help" | "-h" => {
                attach_console();
                println!(
                    "PC Power Monitor {}\n\nPantau daya PC realtime dan perkiraan biaya listrik (Rp).\n\nPenggunaan: pc-power-monitor [--autostart]\n  --autostart  mulai tersembunyi di tray\n  --version    tampilkan versi\n  --help       tampilkan bantuan ini",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            "--version" | "-V" => {
                attach_console();
                println!("pc-power-monitor {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--autostart" => autostart_arg = true,
            "--wait-pid" => wait_pid = args.next().and_then(|v| v.parse().ok()),
            _ => {}
        }
    }
    if let Some(pid) = wait_pid {
        platform::wait_for_pid(pid);
    }
    if let Ok(exe) = std::env::current_exe() {
        update::cleanup_old(&exe);
    }
    let _instance = match single_instance::SingleInstance::new("pc-power-monitor") {
        Ok(i) if i.is_single() => Some(i),
        Ok(_) => {
            platform::bring_to_front();
            return Ok(());
        }
        Err(_) => None,
    };

    platform::cleanup_legacy_autostart();
    platform::reconcile_autostart();
    let tray_ok = platform::create_tray();
    let hidden = autostart_arg && tray_ok;

    let core = Arc::new(Mutex::new(state::Core::load(store::data_dir())));
    {
        let c = core.lock().unwrap();
        ui::theme::set_dark(platform::resolve_dark(&c.config.theme));
    }
    let (tx, rx) = mpsc::channel();
    app::spawn_worker(core.clone(), tx.clone());
    let rx = Arc::new(Mutex::new(rx));

    let icon =
        platform::icon_rgba().and_then(|(rgba, w, h)| window::icon::from_rgba(rgba, w, h).ok());

    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut window_settings = window::Settings {
        size: Size::new(1100.0, 760.0),
        min_size: Some(Size::new(880.0, 600.0)),
        position: window::Position::Centered,
        visible: !hidden,
        icon,
        exit_on_close_request: false,
        ..Default::default()
    };
    #[cfg(target_os = "linux")]
    {
        // Match the .desktop file basename so docks/taskbars group the
        // window with the installed icon.
        window_settings.platform_specific.application_id = "pc-power-monitor".to_string();
    }

    let boot_core = core.clone();
    let boot_rx = rx.clone();
    let boot_tx = tx.clone();

    iced::application(
        move || {
            let state = app::App::new(boot_core.clone(), boot_rx.clone(), boot_tx.clone(), hidden);
            (state, app::App::boot())
        },
        app::App::update,
        app::App::view,
    )
    .title("PC Power Monitor")
    .theme(app::App::theme)
    .subscription(app::App::subscription)
    .style(|_, _| iced::theme::Style {
        background_color: ui::theme::bg(),
        text_color: ui::theme::ink(),
    })
    .window(window_settings)
    .font(include_bytes!("../assets/fonts/BarlowCondensed-SemiBold.ttf").as_slice())
    .font(include_bytes!("../assets/fonts/BarlowCondensed-Bold.ttf").as_slice())
    .font(include_bytes!("../assets/fonts/ShareTechMono-Regular.ttf").as_slice())
    .antialiasing(true)
    .run()
}
