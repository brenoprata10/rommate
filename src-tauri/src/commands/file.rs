use crate::{
    enums::error::Error,
    models::downloaded_rom::DownloadedRom,
    services::{file::FileService, installed_rom_scan::InstalledRomScanService},
};
use tauri::State;

#[tauri::command]
pub async fn command_is_file_downloaded(
    file_name: String,
    platform_slug: String,
    is_multi_file: bool,
) -> Result<bool, Error> {
    FileService::is_downloaded(file_name, platform_slug, is_multi_file).await
}

#[tauri::command]
pub async fn command_delete_downloaded_rom(
    file_name: String,
    platform_slug: String,
    is_multi_file: bool,
) -> Result<(), Error> {
    FileService::delete_downloaded_rom(file_name, platform_slug, is_multi_file)
}

#[tauri::command]
pub async fn command_list_downloaded_roms(
    scan_id: String,
    scan_service: State<'_, InstalledRomScanService>,
) -> Result<Option<Vec<DownloadedRom>>, Error> {
    scan_service.scan(scan_id).await
}

#[tauri::command]
pub async fn command_cancel_downloaded_rom_scan(
    scan_id: String,
    scan_service: State<'_, InstalledRomScanService>,
) -> Result<(), Error> {
    scan_service.cancel(&scan_id);
    Ok(())
}

#[tauri::command]
pub async fn command_open_download_directory(platform_slug: Option<String>) -> Result<(), Error> {
    FileService::open_download_directory(platform_slug)
}
