use tauri::AppHandle;

use crate::{
    enums::error::Error,
    services::rom_save::{LocalSaveFile, RomSaveService},
};

#[tauri::command]
pub async fn command_read_local_save_file(
    app_handle: AppHandle,
    rom_id: i32,
) -> Result<Option<LocalSaveFile>, Error> {
    RomSaveService::read_local_save_file(&app_handle, rom_id).await
}

#[tauri::command]
pub async fn command_write_local_save_file(
    app_handle: AppHandle,
    rom_id: i32,
    extension: String,
    bytes: Vec<u8>,
) -> Result<(), Error> {
    RomSaveService::write_local_save_file(&app_handle, rom_id, &extension, &bytes).await
}

#[tauri::command]
pub async fn command_delete_local_save_file(
    app_handle: AppHandle,
    rom_id: i32,
    extension: String,
) -> Result<(), Error> {
    RomSaveService::delete_local_save_file(&app_handle, rom_id, &extension).await
}
