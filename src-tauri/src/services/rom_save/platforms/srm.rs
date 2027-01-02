use std::fs;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::{
    enums::error::Error,
    models::rom::Rom,
    services::{
        app_settings::AppSettingsService,
        file::FileService,
        rom_save::{
            backend::{SaveBackend, SaveDeleteTarget, SaveWriteTarget},
            common::{invalid_save_file, persist_bytes, remove_save_file},
            types::LocalSaveFile,
        },
    },
};

pub struct SrmSaveBackend;

#[async_trait]
impl SaveBackend for SrmSaveBackend {
    async fn read_local_save_file(&self, rom: &Rom) -> Result<LocalSaveFile, Error> {
        let save_dir = AppSettingsService::get_rom_save_dir(&rom.platform_fs_slug)?;
        let screenshot_dir = AppSettingsService::get_rom_state_dir(&rom.platform_fs_slug)?;
        if !save_dir.try_exists()? {
            return Err(Error::NotFound("SRM save file not found.".to_string()));
        }

        let (save, _) =
            FileService::open_by_stem(&rom.fs_name_no_ext, ".srm", &save_dir.to_string_lossy())
                .await?;
        let updated_at: DateTime<Utc> = save.metadata()?.modified()?.into();
        let bytes = FileService::read_file_to_buffer(save)?;
        let screenshot_bytes = if screenshot_dir.try_exists()? {
            match FileService::open_by_stem(
                &rom.fs_name_no_ext,
                ".png",
                &screenshot_dir.to_string_lossy(),
            )
            .await
            {
                Ok((screenshot, _)) => Some(FileService::read_file_to_buffer(screenshot)?),
                Err(Error::NotFound(_)) => None,
                Err(error) => return Err(error),
            }
        } else {
            None
        };

        Ok(LocalSaveFile {
            file_name: format!("{}.srm", rom.fs_name_no_ext.trim()),
            bytes,
            updated_at,
            screenshot_bytes,
        })
    }

    async fn write_local_save_file(
        &self,
        rom: &Rom,
        target: SaveWriteTarget<'_>,
        bytes: &[u8],
    ) -> Result<(), Error> {
        if !matches!(target, SaveWriteTarget::Srm) {
            return Err(invalid_save_file("Invalid save target for SRM backend."));
        }
        let path = AppSettingsService::get_rom_save_dir(&rom.platform_fs_slug)?
            .join(format!("{}.srm", rom.fs_name_no_ext.trim()));
        let directory = path
            .parent()
            .ok_or_else(|| invalid_save_file("Invalid save path."))?;
        fs::create_dir_all(directory)?;
        persist_bytes(&path, bytes)
    }

    async fn delete_local_save_file(
        &self,
        rom: &Rom,
        target: SaveDeleteTarget<'_>,
    ) -> Result<(), Error> {
        if !matches!(target, SaveDeleteTarget::Srm) {
            return Err(invalid_save_file("Invalid save target for SRM backend."));
        }
        let path = AppSettingsService::get_rom_save_dir(&rom.platform_fs_slug)?
            .join(format!("{}.srm", rom.fs_name_no_ext.trim()));
        remove_save_file(path)
    }
}
