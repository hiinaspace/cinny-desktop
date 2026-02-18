#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

// mod menu;

use std::sync::Mutex;
use tauri::Manager;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

struct ToggleItem(Mutex<MenuItem<tauri::Wry>>);

fn toggle_window_visibility(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
        set_toggle_label(app, !visible);
    }
}

fn set_toggle_label(app: &tauri::AppHandle, window_visible: bool) {
    let label = if window_visible { "Hide Cinny" } else { "Show Cinny" };
    if let Some(state) = app.try_state::<ToggleItem>() {
        let _ = state.0.lock().map(|item| { let _ = item.set_text(label); });
    }
}

pub fn run() {
    let port: u16 = 44548;
    let context = tauri::generate_context!();
    let mut builder = tauri::Builder::default();

    // #[cfg(target_os = "macos")]
    // {
    //     builder = builder.menu(menu::menu());
    // }

    // The localhost plugin serves embedded assets over HTTP.
    // Only needed in production; in dev mode, vite serves on devUrl.
    #[cfg(not(debug_assertions))]
    {
        builder = builder.plugin(tauri_plugin_localhost::Builder::new(port).build());
    }

    builder
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(move |app| {
            // In production, redirect the main window to the localhost plugin.
            // In dev mode, Tauri uses devUrl from tauri.conf.json automatically.
            #[cfg(not(debug_assertions))]
            {
                let main_window = app.get_webview_window("main").unwrap();
                let url = format!("http://localhost:{}", port);
                main_window.navigate(url.parse().unwrap())?;
            }

            // Build system tray
            let toggle = MenuItem::with_id(app, "toggle", "Hide Cinny", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &quit])?;

            app.manage(ToggleItem(Mutex::new(toggle)));

            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("Cinny")
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_window_visibility(tray.app_handle());
                    }
                })
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "toggle" => {
                        toggle_window_visibility(app);
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
                set_toggle_label(window.app_handle(), false);
            }
        })
        .run(context)
        .expect("error while building tauri application");
}
