#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

// mod menu;

use tauri::Manager;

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
            let _ = app;
            Ok(())
        })
        .run(context)
        .expect("error while building tauri application");
}
