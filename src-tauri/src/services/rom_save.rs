use chrono::{DateTime, Utc};
use serde::Serialize;
use std::{fs, io::Write, path::PathBuf};
use tauri::AppHandle;

use crate::{
    enums::error::Error,
    services::{downloader::DownloaderService, file::FileService, rom::RomService},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalSaveFile {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub updated_at: DateTime<Utc>,
    pub screenshot_bytes: Option<Vec<u8>>,
}

pub struct RomSaveService {}

impl RomSaveService {
    pub async fn read_local_save_file(
        app_handle: &AppHandle,
        rom_id: i32,
    ) -> Result<Option<LocalSaveFile>, Error> {
        let rom = RomService::get_rom_by_id(app_handle, rom_id).await?;
        let save_dir = DownloaderService::get_rom_save_dir(&rom.platform_fs_slug)?;
        let screenshot_dir = DownloaderService::get_rom_state_dir(&rom.platform_fs_slug)?;
        fs::create_dir_all(&save_dir)?;
        fs::create_dir_all(&screenshot_dir)?;

        let (save, _save_path) =
            match FileService::open_by_stem(&rom.fs_name_no_ext, ".srm", &save_dir).await {
                Ok(save) => save,
                Err(Error::NotFound(_)) => return Ok(None),
                Err(error) => return Err(error),
            };
        let updated_at: DateTime<Utc> = save.metadata()?.modified()?.into();
        let bytes = FileService::read_file_to_buffer(save)?;
        let screenshot_bytes =
            match FileService::open_by_stem(&rom.fs_name_no_ext, ".png", &screenshot_dir).await {
                Ok((screenshot, _)) => Some(FileService::read_file_to_buffer(screenshot)?),
                Err(Error::NotFound(_)) => None,
                Err(error) => return Err(error),
            };

        Ok(Some(LocalSaveFile {
            file_name: format!("{}.srm", rom.fs_name_no_ext.trim()),
            bytes,
            updated_at,
            screenshot_bytes,
        }))
    }

    pub async fn write_local_save_file(
        app_handle: &AppHandle,
        rom_id: i32,
        extension: &str,
        bytes: &[u8],
    ) -> Result<(), Error> {
        validate_extension(extension)?;

        let rom = RomService::get_rom_by_id(app_handle, rom_id).await?;
        let directory = DownloaderService::get_rom_save_dir(&rom.platform_fs_slug)?;
        fs::create_dir_all(&directory)?;
        let path =
            PathBuf::from(directory).join(format!("{}.{extension}", rom.fs_name_no_ext.trim()));
        let mut temporary = tempfile::NamedTempFile::new_in(
            path.parent()
                .ok_or_else(|| Error::InternalServer("Invalid save path.".to_string()))?,
        )?;
        temporary.write_all(bytes)?;
        temporary.as_file().sync_all()?;
        temporary
            .persist(&path)
            .map_err(|error| Error::Io(error.error))?;
        Ok(())
    }

    pub async fn delete_local_save_file(
        app_handle: &AppHandle,
        rom_id: i32,
        extension: &str,
    ) -> Result<(), Error> {
        validate_extension(extension)?;

        let rom = RomService::get_rom_by_id(app_handle, rom_id).await?;
        let path = PathBuf::from(DownloaderService::get_rom_save_dir(&rom.platform_fs_slug)?)
            .join(format!("{}.{extension}", rom.fs_name_no_ext.trim()));
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

fn validate_extension(extension: &str) -> Result<(), Error> {
    if extension.is_empty() || !extension.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err(Error::InternalServer(
            "Invalid save file extension.".to_string(),
        ));
    }
    Ok(())
}
