#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod configuration;

use kiwi_talk_system::get_system_info;
use log::info;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, DeviceEventFilter, Manager, RunEvent, Runtime, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_log::{Target, TargetKind};
use tauri_plugin_window_state::{StateFlags, WindowExt};

#[cfg(target_os = "macos")]
use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};

#[cfg(target_os = "windows")]
use window_vibrancy::apply_acrylic;

fn create_main_window<R: Runtime>(manager: &impl Manager<R>) -> anyhow::Result<WebviewWindow<R>> {
    let window_builder =
        WebviewWindowBuilder::new(manager, "main", WebviewUrl::App("index.html".into()))
            .inner_size(1280.0, 720.0)
            .resizable(true)
            .title("KiwiTalk")
            .decorations(false)
            .visible(false);

    #[cfg(target_os = "linux")]
    // TODO: see https://github.com/tauri-apps/tao/issues/470 (original winit supports `window.set_blur(true)`)
    let window = window_builder.build()?;
    #[cfg(not(target_os = "linux"))]
    let window = window_builder.transparent(true).build()?;

    #[cfg(target_os = "macos")]
    #[allow(deprecated)]
    apply_vibrancy(
        &window,
        NSVisualEffectMaterial::MediumLight,
        None,
        Some(10.0),
    )
    .expect("Unsupported platform! 'apply_vibrancy' is only supported on macOS");

    #[cfg(target_os = "windows")]
    apply_acrylic(&window, Some((0, 0, 0, 125)))
        .expect("Unsupported platform! 'apply_blur' is only supported on Windows");

    // Shadow support is built into Tauri 2 (replaces the window-shadows crate).
    window.set_shadow(true).ok();
    window.restore_state(StateFlags::all())?;

    Ok(window)
}

async fn init_app(handle: &AppHandle) -> anyhow::Result<()> {
    // Must run first: populates the global `SystemInfo` other setup steps rely on.
    kiwi_talk_system::setup(handle.path()).await?;

    // Recommended to be registered first in Tauri 2.
    handle.plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
        info!(
            "app: {} argv: {argv:?} cwd: {cwd:?}",
            &app.package_info().name
        );
    }))?;

    handle.plugin(
        tauri_plugin_log::Builder::new()
            .targets([
                Target::new(TargetKind::Folder {
                    path: get_system_info().data_dir.join("logs"),
                    file_name: None,
                }),
                Target::new(TargetKind::Stderr),
                Target::new(TargetKind::Webview),
            ])
            .level(
                #[cfg(not(debug_assertions))]
                log::LevelFilter::Info,
                #[cfg(debug_assertions)]
                log::LevelFilter::Trace,
            )
            .build(),
    )?;
    handle.plugin(tauri_plugin_window_state::Builder::default().build())?;
    handle.plugin(tauri_plugin_dialog::init())?;
    handle.plugin(tauri_plugin_notification::init())?;
    handle.plugin(tauri_plugin_updater::Builder::new().build())?;
    handle.plugin(tauri_plugin_http::init())?;

    // Manage the state used by the application commands (previously split across
    // the `api`/`client`/`configuration` plugins).
    kiwi_talk_api::setup(handle);
    kiwi_talk_client::setup(handle);
    configuration::setup(handle);

    Ok(())
}

fn show_window(app: &AppHandle<impl Runtime>) {
    let main_window = if let Some(window) = app.get_webview_window("main") {
        window
    } else {
        let window = create_main_window(app).unwrap();
        window.restore_state(StateFlags::all()).unwrap();
        window.show().unwrap();

        window
    };
    main_window.set_focus().unwrap();
}

fn setup_tray<R: Runtime>(app: &AppHandle<R>) -> anyhow::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?; // TODO tag for translation
    let quit_item = MenuItem::with_id(app, "quit", "Quit KiwiTalk", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

    TrayIconBuilder::with_id("main")
        .icon(app.default_window_icon().unwrap().clone())
        .icon_as_template(true)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tauri::async_runtime::set(tokio::runtime::Handle::current());

    let app = tauri::Builder::default()
        .device_event_filter(DeviceEventFilter::Never)
        .invoke_handler(tauri::generate_handler![
            kiwi_talk_system::get_device_locale,
            kiwi_talk_system::get_device_name,
            kiwi_talk_api::auth::logon,
            kiwi_talk_api::auth::login,
            kiwi_talk_api::auth::logout,
            kiwi_talk_api::auth::auto_login,
            kiwi_talk_api::auth::register_device,
            kiwi_talk_api::auth::request_passcode,
            kiwi_talk_api::auth::default_login_form,
            kiwi_talk_api::profile::me_profile,
            kiwi_talk_api::profile::friend_profile,
            kiwi_talk_api::friend::update_friends,
            kiwi_talk_client::created,
            kiwi_talk_client::create,
            kiwi_talk_client::destroy,
            kiwi_talk_client::next_event,
            kiwi_talk_client::channel_list::channel_list,
            kiwi_talk_client::channel::load_channel,
            kiwi_talk_client::channel::channel_send_text,
            kiwi_talk_client::channel::channel_load_chat,
            kiwi_talk_client::channel::normal::normal_channel_read_chat,
            configuration::load,
            configuration::save,
        ])
        .build(tauri::generate_context!())?;

    if let Err(err) = init_app(app.handle()).await {
        app.dialog()
            .message(format!("{:?}", err))
            .title("KiwiTalk Startup Fatal Error")
            .blocking_show();
        app.run(|_, _| {});

        return Ok(());
    }

    setup_tray(app.handle())?;

    let main_window = create_main_window(&app)?;
    main_window.show()?;

    #[cfg(debug_assertions)]
    {
        main_window.open_devtools();
    }

    app.run(|_, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            api.prevent_exit();
        }
    });

    Ok(())
}
