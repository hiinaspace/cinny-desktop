#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

// mod menu;

use tauri::{webview::WebviewWindowBuilder, WebviewUrl};

pub fn run() {
    let port: u16 = 44548;
    let context = tauri::generate_context!();
    let builder = tauri::Builder::default();

    // #[cfg(target_os = "macos")]
    // {
    //     builder = builder.menu(menu::menu());
    // }

    builder
        .plugin(tauri_plugin_localhost::Builder::new(port).build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(move |app| {
            let mut main_window = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "main")
                .cloned()
                .expect("missing `main` window config");

            main_window.url = if cfg!(debug_assertions) {
                WebviewUrl::External(
                    app.config()
                        .build
                        .dev_url
                        .clone()
                        .expect("missing `build.devUrl`"),
                )
            } else {
                let url = format!("http://localhost:{port}").parse().unwrap();
                WebviewUrl::External(url)
            };

            WebviewWindowBuilder::from_config(app, &main_window)?.build()?;
            Ok(())
        })
        .run(context)
        .expect("error while building tauri application");
}
