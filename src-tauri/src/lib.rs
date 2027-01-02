use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderName, HeaderValue, Method},
    routing::{any, get, post},
    Router,
};

use std::collections::HashMap;
use std::sync::Mutex;
use tower_http::cors::{AllowHeaders, AllowMethods, AllowOrigin, CorsLayer};

use commands::app_settings::{command_get_download_path, command_set_download_path};
use commands::asset::command_get_asset;
use commands::auth::{command_clear_persistent_login, command_store_persistent_login};
use commands::collection::command_get_collections;
use commands::downloader::{command_cancel_download, command_download_rom};
use commands::external_link::command_open_external_url;
use commands::file::{
    command_cancel_downloaded_rom_scan, command_delete_downloaded_rom, command_is_file_downloaded,
    command_list_downloaded_roms, command_open_download_directory,
};
use commands::platform::command_get_platforms;
use commands::process::command_restart_app;
use commands::retroarch::command_play_retroarch_game;
use commands::rom::{
    command_get_recently_added, command_get_recently_played, command_get_rom_by_id,
    command_get_roms, command_get_roms_by_collection_id, command_get_roms_by_platform_id,
};
use commands::rom_save::{
    command_delete_local_save_file, command_read_local_save_file, command_write_local_save_file,
};
use commands::stat::command_get_stats;
use commands::suggestion_section::{command_get_random_section, command_get_sections};
use commands::user::{command_get_logged_in_user, command_get_users};

use crate::proxy::{get_target, proxy, proxy_websocket, set_target, ProxyAppState};
use services::{
    downloader::DownloadControl, external_link::ExternalLinkService,
    installed_rom_scan::InstalledRomScanService,
};

const MAX_PROXY_REQUEST_BODY_BYTES: usize = 512 * 1024 * 1024;

mod commands;
mod credentials;
mod enums;
mod gst_env;
mod models;
mod proxy;
mod romm;
mod services;

fn initialize_app_settings(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    services::app_settings::AppSettingsService::initialize_store(app)?;
    Ok(())
}

pub struct AppState {
    pub downloads: HashMap<String, DownloadControl>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    gst_env::clear_apprun_gstreamer_paths();

    let proxy_state = ProxyAppState::new();

    tauri::Builder::default()
        .manage(proxy_state.clone())
        .manage(InstalledRomScanService::default())
        .setup(move |app| {
            initialize_app_settings(app.handle())?;
            let navigation_app = app.handle().clone();
            let new_window_app = app.handle().clone();
            let _main_window = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("/login".into()),
            )
            .title("Rommate")
            .inner_size(1920.0, 1080.0)
            .fullscreen(false)
            .on_navigation(move |url| {
                if ExternalLinkService::is_internal_app_url(url) {
                    return true;
                }
                if ExternalLinkService::is_supported_external_url(url) {
                    if let Err(error) = ExternalLinkService::open_external_url(&navigation_app, url)
                    {
                        eprintln!("Could not open external link: {error}");
                    }
                }
                false
            })
            .on_new_window(move |url, _features| {
                if ExternalLinkService::is_internal_app_url(&url) {
                    return tauri::webview::NewWindowResponse::Allow;
                }
                if ExternalLinkService::is_supported_external_url(&url) {
                    if let Err(error) =
                        ExternalLinkService::open_external_url(&new_window_app, &url)
                    {
                        eprintln!("Could not open external link: {error}");
                    }
                }
                tauri::webview::NewWindowResponse::Deny
            })
            .build()?;

            #[cfg(feature = "diagnostic-devtools")]
            _main_window.open_devtools();

            let listener = std::net::TcpListener::bind("127.0.0.1:5080")?;
            listener.set_nonblocking(true)?;
            let proxy_state = proxy_state.clone();
            tauri::async_runtime::spawn(async move {
                let listener = match tokio::net::TcpListener::from_std(listener) {
                    Ok(listener) => listener,
                    Err(error) => {
                        eprintln!("Could not initialize the local proxy listener: {error}");
                        return;
                    }
                };
                let cors = CorsLayer::new()
                    .allow_origin(AllowOrigin::list([
                        HeaderValue::from_static("tauri://localhost"),
                        HeaderValue::from_static("http://tauri.localhost"),
                        HeaderValue::from_static("https://tauri.localhost"),
                    ]))
                    .allow_methods(AllowMethods::list([
                        Method::GET,
                        Method::HEAD,
                        Method::POST,
                        Method::PUT,
                        Method::PATCH,
                        Method::DELETE,
                        Method::OPTIONS,
                    ]))
                    .allow_headers(AllowHeaders::list([
                        header::ACCEPT,
                        header::AUTHORIZATION,
                        header::CACHE_CONTROL,
                        header::CONTENT_TYPE,
                        header::PRAGMA,
                        header::RANGE,
                        HeaderName::from_static("x-csrftoken"),
                        HeaderName::from_static("x-upload-platform"),
                        HeaderName::from_static("x-upload-filename"),
                        HeaderName::from_static("x-upload-total-size"),
                        HeaderName::from_static("x-upload-total-chunks"),
                        HeaderName::from_static("x-chunk-index"),
                    ]))
                    .expose_headers([header::RETRY_AFTER])
                    .allow_credentials(false);

                let proxy_app = Router::new()
                    .route("/api/target", post(set_target))
                    .route("/api/target", get(get_target))
                    .route("/ws/socket.io", get(proxy_websocket))
                    .route("/ws/socket.io/", get(proxy_websocket))
                    .route("/{*rest}", any(proxy))
                    .layer(DefaultBodyLimit::max(MAX_PROXY_REQUEST_BODY_BYTES))
                    .layer(cors)
                    .with_state(proxy_state);

                let _ = axum::serve(listener, proxy_app).await;
            });
            Ok(())
        })
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .manage(Mutex::new(AppState {
            downloads: HashMap::<String, DownloadControl>::new(),
        }))
        .plugin(tauri_plugin_store::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            command_store_persistent_login,
            command_clear_persistent_login,
            command_get_users,
            command_get_logged_in_user,
            command_get_roms,
            command_get_recently_played,
            command_get_recently_added,
            command_get_platforms,
            command_get_rom_by_id,
            command_get_collections,
            command_get_asset,
            command_get_roms_by_collection_id,
            command_get_roms_by_platform_id,
            command_download_rom,
            command_cancel_download,
            command_is_file_downloaded,
            command_list_downloaded_roms,
            command_cancel_downloaded_rom_scan,
            command_delete_downloaded_rom,
            command_open_download_directory,
            command_restart_app,
            command_play_retroarch_game,
            command_read_local_save_file,
            command_write_local_save_file,
            command_delete_local_save_file,
            command_get_stats,
            command_get_sections,
            command_get_random_section,
            command_open_external_url,
            command_get_download_path,
            command_set_download_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
