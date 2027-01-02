use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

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

pub struct GameCubeSaveBackend;

#[async_trait]
impl SaveBackend for GameCubeSaveBackend {
    async fn read_local_save_file(&self, rom: &Rom) -> Result<LocalSaveFile, Error> {
        let card_dir = gamecube_card_dir(rom)?;
        let (file, path) = find_gamecube_save(rom, &card_dir)?;
        let updated_at: DateTime<Utc> = file.metadata()?.modified()?.into();
        let bytes = FileService::read_file_to_buffer(file)?;
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| invalid_save_file("Invalid GameCube save filename."))?
            .to_string();
        Ok(LocalSaveFile {
            file_name,
            bytes,
            updated_at,
            screenshot_bytes: None,
        })
    }

    async fn write_local_save_file(
        &self,
        rom: &Rom,
        target: SaveWriteTarget<'_>,
        bytes: &[u8],
    ) -> Result<(), Error> {
        let file_name = if let SaveWriteTarget::GameCube { file_name } = target {
            file_name
        } else {
            return Err(invalid_save_file(
                "Invalid save target for GameCube backend.",
            ));
        };
        let path = gamecube_save_path(rom, file_name)?;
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
        let file_name = if let SaveDeleteTarget::GameCube { file_name } = target {
            file_name
        } else {
            return Err(invalid_save_file(
                "Invalid save target for GameCube backend.",
            ));
        };
        let card_dir = gamecube_card_dir(rom)?;
        let path = match file_name {
            Some(file_name) => gamecube_save_path(rom, file_name)?,
            None => match find_gamecube_save(rom, &card_dir) {
                Ok((_, path)) => path,
                Err(Error::NotFound(_)) => return Ok(()),
                Err(error) => return Err(error),
            },
        };
        remove_save_file(path)
    }
}

fn gamecube_card_dir(rom: &Rom) -> Result<PathBuf, Error> {
    let root = AppSettingsService::get_rom_save_dir("ngc")?;
    gamecube_card_dir_in(&root, gamecube_title_id(rom)?)
}

fn gamecube_card_dir_in(root: &Path, target: &str) -> Result<PathBuf, Error> {
    let region = gamecube_region(target)?;
    Ok(root.join("User").join("GC").join(region).join("Card A"))
}

fn gamecube_title_id(rom: &Rom) -> Result<&str, Error> {
    rom.save_target
        .as_deref()
        .filter(|target| {
            target.len() == 4 && target.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
        .ok_or_else(|| invalid_save_file("GameCube ROM has no valid save target."))
}

fn gamecube_region(target: &str) -> Result<&'static str, Error> {
    match target
        .as_bytes()
        .last()
        .map(|byte| byte.to_ascii_uppercase())
    {
        Some(b'E') => Ok("USA"),
        Some(b'J') => Ok("JAP"),
        Some(b'P' | b'D' | b'F' | b'I' | b'S') => Ok("EUR"),
        Some(b'K') => Ok("KOR"),
        _ => Err(invalid_save_file(
            "GameCube save target has an unsupported region code.",
        )),
    }
}

fn find_gamecube_save(rom: &Rom, card_dir: &Path) -> Result<(File, PathBuf), Error> {
    let target = gamecube_title_id(rom)?.to_ascii_uppercase();
    if !card_dir.try_exists()? {
        return Err(Error::NotFound("GameCube save file not found.".to_string()));
    }
    for entry in fs::read_dir(card_dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let is_gci = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("gci"));
        let matches_target = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| filename_matches_target(name, &target));
        if is_gci && matches_target {
            return Ok((File::open(&path)?, path));
        }
    }
    Err(Error::NotFound("GameCube save file not found.".to_string()))
}

fn gamecube_save_path(rom: &Rom, file_name: &str) -> Result<PathBuf, Error> {
    validate_gamecube_file_name(gamecube_title_id(rom)?, file_name)?;
    Ok(gamecube_card_dir(rom)?.join(file_name))
}

fn validate_gamecube_file_name(target: &str, file_name: &str) -> Result<(), Error> {
    let path = Path::new(file_name);
    let is_plain_name = path.file_name().and_then(|name| name.to_str()) == Some(file_name);
    let is_gci = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("gci"));
    let matches_target = filename_matches_target(file_name, target);
    if !is_plain_name || !is_gci || !matches_target {
        return Err(invalid_save_file("Invalid GameCube save filename."));
    }
    Ok(())
}

fn filename_matches_target(file_name: &str, target: &str) -> bool {
    file_name
        .to_ascii_uppercase()
        .contains(&target.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        filename_matches_target, gamecube_card_dir_in, gamecube_region, validate_gamecube_file_name,
    };

    #[test]
    fn maps_gamecube_title_id_regions_to_dolphin_directories() {
        assert_eq!(gamecube_region("GZ2E").unwrap(), "USA");
        assert_eq!(gamecube_region("GZ2P").unwrap(), "EUR");
        assert_eq!(gamecube_region("GZ2J").unwrap(), "JAP");
        assert_eq!(gamecube_region("GZ2K").unwrap(), "KOR");
        assert!(gamecube_region("GZ2X").is_err());
    }

    #[test]
    fn builds_the_dolphin_memory_card_path_under_ngc_saves() {
        assert_eq!(
            gamecube_card_dir_in(Path::new("/home/user/Rommate/saves/ngc"), "GZ2E").unwrap(),
            Path::new("/home/user/Rommate/saves/ngc/User/GC/USA/Card A")
        );
    }

    #[test]
    fn matches_gci_names_by_case_insensitive_save_target() {
        assert!(filename_matches_target("01-GZ2E-gczelda2.gci", "GZ2E"));
        assert!(!filename_matches_target("01-GZ2P-gczelda2.gci", "GZ2E"));
    }

    #[test]
    fn only_accepts_plain_matching_gci_file_names() {
        assert!(validate_gamecube_file_name("GZ2E", "01-GZ2E-gczelda2.gci").is_ok());
        assert!(validate_gamecube_file_name("GZ2E", "../01-GZ2E.gci").is_err());
        assert!(validate_gamecube_file_name("GZ2E", "01-GZ2P.gci").is_err());
        assert!(validate_gamecube_file_name("GZ2E", "01-GZ2E.srm").is_err());
    }
}
