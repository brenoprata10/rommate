use tauri::{ipc::Channel, AppHandle};

use crate::{
    enums::{app_settings_event::AppSettingsEvent, error::Error},
    services::app_settings::AppSettingsService,
};

#[tauri::command]
pub fn command_get_download_path(app: AppHandle) -> Result<String, Error> {
    AppSettingsService::get_download_path(&app)
}

#[tauri::command]
pub fn command_set_download_path(
    app: AppHandle,
    path: String,
    on_event: Channel<AppSettingsEvent>,
) -> Result<(), Error> {
    AppSettingsService::set_download_path(&app, path, on_event)
}
