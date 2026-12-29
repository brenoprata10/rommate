mod backend;
mod common;
mod platforms;
mod types;

use tauri::AppHandle;

use crate::{enums::error::Error, services::rom::RomService};

pub use types::LocalSaveFile;

pub struct RomSaveService {}

impl RomSaveService {
    pub async fn read_local_save_file(
        app_handle: &AppHandle,
        rom_id: i32,
    ) -> Result<LocalSaveFile, Error> {
        let rom = RomService::get_rom_by_id(app_handle, rom_id).await?;
        backend::for_rom(&rom).read_local_save_file(&rom).await
    }

    pub async fn write_local_save_file(
        app_handle: &AppHandle,
        rom_id: i32,
        file_name: Option<&str>,
        bytes: &[u8],
    ) -> Result<(), Error> {
        let rom = RomService::get_rom_by_id(app_handle, rom_id).await?;
        let target = backend::write_target_for_platform(&rom.platform_slug, file_name)?;
        backend::for_rom(&rom)
            .write_local_save_file(&rom, target, bytes)
            .await
    }

    pub async fn delete_local_save_file(
        app_handle: &AppHandle,
        rom_id: i32,
        file_name: Option<&str>,
    ) -> Result<(), Error> {
        let rom = RomService::get_rom_by_id(app_handle, rom_id).await?;
        let target = backend::delete_target_for_platform(&rom.platform_slug, file_name);
        backend::for_rom(&rom)
            .delete_local_save_file(&rom, target)
            .await
    }
}
