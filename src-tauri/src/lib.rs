mod build_time;
mod cached;
mod comments;
mod database;
mod error;
mod prefs;
mod restore;
mod server;
pub mod services;
mod state;
mod utils;

use crate::error::{ResultExt, TauriResult};
use crate::{services::commands::toggle_channel, state::ManagerExt};
use chrono::Utc;
#[cfg(target_os = "macos")]
use tauri::RunEvent;
use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Emitter, Manager, WebviewWindow, WindowEvent};
use tauri_plugin_log::{FileOpenStrategy, RotationStrategy, Target, TargetKind, fern};

type WindowBuilder<'a> = tauri::WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;

pub const APP_NAME: &str = "MofuChat";

// Intentionally not using SemVer like how our Cargo crate does because
// it currently does not make sense due to our current development stage.
pub const APP_VERSION: &str = build_time::mofu_build_ver();

async fn open_window(
    app: AppHandle,
    label: &str,
    url: tauri::WebviewUrl,
    setup: impl for<'a> FnOnce(WindowBuilder<'a>) -> WindowBuilder<'a>,
) -> TauriResult<WebviewWindow> {
    if let Some(window) = app.get_webview_window(label) {
        window.show()?;
        window.set_focus()?;
        return Ok(window);
    }

    let window = tauri::WebviewWindowBuilder::new(&app, label, url)
        .fullscreen(false)
        .resizable(true)
        .inner_size(900.0, 600.0)
        .min_inner_size(900.0, 600.0)
        .title(APP_NAME)
        .visible(false)
        .transparent(true);

    #[cfg(target_os = "windows")]
    let window = window
        .no_redirection_bitmap(true)
        .scroll_bar_style(tauri::webview::ScrollBarStyle::FluentOverlay);

    #[cfg(target_os = "macos")]
    let window = window
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);

    let window = setup(window);

    let prefs = app.lock_prefs().await;
    let dark_mode = prefs.config.config.ui.dark_mode;
    drop(prefs);

    let window = window.build()?;
    apply_window_effects(&app, &window, dark_mode).tauri()?;
    // window.show()?;

    Ok(window)
}

#[tauri::command]
fn get_version() -> String {
    APP_VERSION.into()
}

#[tauri::command]
async fn open_logs_window(app: AppHandle) -> TauriResult<()> {
    open_window(
        app,
        "logs",
        tauri::WebviewUrl::App("/logs".into()),
        |window| {
            window
                .inner_size(400.0, 600.0)
                .min_inner_size(400.0, 600.0)
                .maximizable(false)
                .minimizable(false)
        },
    )
    .await?;
    Ok(())
}

#[tauri::command]
async fn open_settings_window(app: AppHandle) -> TauriResult<()> {
    open_window(
        app,
        "settings",
        tauri::WebviewUrl::App("/settings".into()),
        |window| window.maximizable(false).minimizable(false),
    )
    .await?;
    Ok(())
}

#[tauri::command]
async fn open_changelogs_window(app: AppHandle) -> TauriResult<()> {
    open_window(
        app,
        "changelogs",
        tauri::WebviewUrl::App("/changelogs".into()),
        |window| window.maximizable(false).minimizable(false),
    )
    .await?;
    Ok(())
}

#[tauri::command]
async fn open_comments_log_search_window(app: AppHandle) -> TauriResult<()> {
    open_window(
        app,
        "commentsLogSearch",
        tauri::WebviewUrl::App("/comments/search".into()),
        |window| window.maximizable(false).minimizable(false),
    )
    .await?;
    Ok(())
}

#[tauri::command]
async fn self_window_appear(window: WebviewWindow) -> TauriResult<()> {
    window.show()?;

    if window.label() == "main" {
        if let Some(splash) = window.app_handle().get_webview_window("splash") {
            let _ = splash.close();
        }
    }

    Ok(())
}

#[tauri::command]
async fn read_logs(app: AppHandle) -> TauriResult<String> {
    let mut path = app.path().app_log_dir()?;
    // This needs to match the product name in tauri.conf.json
    path.push("MofuChat.log");
    let log = tokio::fs::read_to_string(&path).await?;
    Ok(log)
}

#[tauri::command]
async fn get_onecomme_port(app: AppHandle) -> Option<u16> {
    app.app_state().server.port().await
}

#[tauri::command]
async fn shutdown(handle: AppHandle) {
    let adapters = &handle.app_state().registry;
    adapters.terminate(&handle).await;
    handle.cleanup_before_exit();
    handle.exit(0);
}

fn apply_window_effects(
    app: &AppHandle,
    window: &WebviewWindow,
    dark_mode: bool,
) -> eyre::Result<()> {
    #[cfg(target_os = "windows")]
    window.set_decorations(false)?;

    let window_ = window.clone();
    let handle = app.clone();

    tauri::async_runtime::spawn(async move {
        let prefs = handle.lock_prefs().await;
        let _ = prefs
            .config
            .config
            .ui
            .apply_window_style(&handle, &window_, dark_mode);
    });

    Ok(())
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error + 'static>> {
    log::info!("{} v{}", APP_NAME, APP_VERSION);

    state::setup(app)?;

    // Show splash first
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        let window = open_window(
            handle,
            "splash",
            tauri::WebviewUrl::App("/splash.html".into()),
            |window| {
                let window = window.resizable(false)
                    .inner_size(500.0, 200.0)
                    .min_inner_size(500.0, 200.0)
                    .center();

                window
            },
        )
        .await
        .unwrap();

        let _ = window.set_decorations(false);
    });

    let monochrome = Image::from_bytes(include_bytes!("../icons/monochrome.png")).unwrap();

    let tray = TrayIconBuilder::new().icon(monochrome.clone()).build(app)?;

    tray.on_tray_icon_event(|icon, event| {
        let main_window = icon.app_handle().get_webview_window("main").unwrap();
        match event {
            #[cfg(target_os = "windows")]
            TrayIconEvent::DoubleClick { button, .. } => {
                use tauri::tray::MouseButton;
                if button == MouseButton::Left {
                    let _ = main_window.show();
                    let _ = main_window.set_focus();
                }
            }

            _ => {}
        }
    });

    tray.set_menu(Some(
        MenuBuilder::new(app)
            .item(
                &MenuItemBuilder::new(APP_NAME)
                    .id("app_name")
                    .enabled(false)
                    .build(app)?,
            )
            .separator()
            .item(&MenuItemBuilder::new("開啟").id("tray_open").build(app)?)
            .item(&MenuItemBuilder::new("退出").id("tray_quit").build(app)?)
            .build()?,
    ))?;

    tray.on_menu_event(|app, event| match event.id.as_ref() {
        "tray_open" => {
            let main_window = app.get_webview_window("main").unwrap();
            let _ = main_window.show();
            let _ = main_window.set_focus();
        }

        "tray_quit" => {
            let handle = app.clone();
            tauri::async_runtime::block_on(async move {
                shutdown(handle).await;
            });
        }

        _ => {}
    });

    // Create a custom titlebar for main window
    // On Windows this will hide decoration and render custom window controls
    // On macOS it expects a hiddenTitle: true and titleBarStyle: overlay

    let handle = app.handle().clone();
    let dark_mode = tauri::async_runtime::block_on(async move {
        let prefs = handle.lock_prefs().await;
        prefs.config.config.ui.dark_mode
    });

    let window = app.get_webview_window("main").unwrap();
    apply_window_effects(&app.handle().clone(), &window, dark_mode)?;

    let handle = app.handle().clone();

    let mut rx = handle.service_tx().subscribe();
    let h = handle.clone();
    tauri::async_runtime::spawn(async move {
        while let Ok(event) = rx.recv().await {
            log::trace!("emit service event: {:?}", &event);
            let _ = h.emit("mofu://services/event", &event);
        }
        log::warn!("emit event out, this is bad");
    });

    let mut rx = handle.event_tx().subscribe();
    let h = handle.clone();
    tauri::async_runtime::spawn(async move {
        while let Ok(event) = rx.recv().await {
            log::trace!("emit app event: {:?}", &event);
            let _ = h.emit("mofu://app/event", &event);
        }
        log::warn!("emit event out, this is bad");
    });

    let h = handle.clone();
    tauri::async_runtime::spawn(async move {
        let prefs = h.lock_prefs().await;
        let ids: Vec<_> = prefs.config.services.iter().map(|s| s.id.clone()).collect();
        drop(prefs);

        // A hack to turn adapters on when they are enabled
        for id in ids {
            let _ = toggle_channel(h.clone(), id).await;
        }
    });

    log::debug!("App setup complete");
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut app = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build());

    #[cfg(desktop)]
    {
        app = app.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let _ = app
                .get_webview_window("main")
                .expect("No main window")
                .set_focus();
        }));
    }

    fn colored_format(
        callback: fern::FormatCallback,
        message: &std::fmt::Arguments<'_>,
        record: &log::Record<'_>,
    ) {
        let timestamp = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);

        let level_color = match record.level() {
            log::Level::Info => "\x1b[92m",
            log::Level::Warn => "\x1b[93m",
            log::Level::Error => "\x1b[91m",
            _ => "\x1b[38;2;128;128;128m",
        };

        callback.finish(format_args!(
            "\x1b[90m{} {}[{}]\x1b[0m {}\x1b[0m",
            timestamp,
            level_color,
            record.target(),
            message
        ))
    }

    fn plain_format(
        callback: fern::FormatCallback,
        message: &std::fmt::Arguments<'_>,
        record: &log::Record<'_>,
    ) {
        let mut buffer = String::new();
        Utc::now()
            .format("[%Y-%m-%d][%H:%M:%S]")
            .write_to(&mut buffer)
            .unwrap();

        callback.finish(format_args!(
            "{}[{}][{}] {}",
            buffer,
            record.target(),
            record.level(),
            message
        ))
    }

    let app = app
        .plugin(
            tauri_plugin_log::Builder::new()
                .clear_targets()
                .clear_format()
                .target(Target::new(TargetKind::Stdout).format(colored_format))
                .target(Target::new(TargetKind::LogDir { file_name: None }).format(plain_format))
                .target(Target::new(TargetKind::Webview).format(plain_format))
                .filter(|metadata| {
                    if metadata.target().starts_with("mofuchat_app_lib") {
                        metadata.level() <= log::Level::Debug
                    } else {
                        metadata.level() <= log::Level::Info
                    }
                })
                .max_file_size(256 * 1024)
                .file_open_strategy(FileOpenStrategy::Rotate)
                .rotation_strategy(RotationStrategy::KeepSome(5))
                .build(),
        )
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_decorum::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(setup)
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if window.label() == "main" {
                    #[cfg(target_os = "macos")]
                    window.hide().unwrap();

                    #[cfg(not(target_os = "macos"))]
                    {
                        let _ = window
                            .app_state()
                            .event_tx()
                            .send(services::AppEvent::CloseRequested);

                        let _ = window.set_focus();
                    }

                    api.prevent_close();
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            open_settings_window,
            open_logs_window,
            open_changelogs_window,
            open_comments_log_search_window,
            read_logs,
            get_onecomme_port,
            get_version,
            shutdown,
            self_window_appear,
            prefs::commands::get_prefs,
            prefs::commands::set_prefs,
            prefs::commands::overwrite_from_onecomme,
            prefs::commands::create_service,
            database::commands::clear_comments_log,
            database::commands::query_comments,
            services::commands::fetch_comments_from_memory,
            services::commands::delete_comment,
            services::commands::clear_comments,
            services::commands::check_supports_url,
            services::commands::toggle_channel,
            restore::commands::copy_templates,
            restore::commands::copy_comments_database,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    #[allow(unused_variables)]
    app.run(|app_handle, event| {
        #[cfg(target_os = "macos")]
        if let RunEvent::Reopen {
            has_visible_windows,
            ..
        } = event
        {
            if !has_visible_windows {
                if let Some(window) = app_handle.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        }
    });
    // .expect("error while running tauri application");
}
