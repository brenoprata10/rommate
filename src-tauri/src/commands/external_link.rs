use crate::services::external_link::ExternalLinkService;
use tauri::AppHandle;

#[tauri::command]
pub fn command_open_external_url(app: AppHandle, url: String) -> Result<(), String> {
    let parsed_url = url::Url::parse(&url).map_err(|error| error.to_string())?;
    ExternalLinkService::open_external_url(&app, &parsed_url)
}
