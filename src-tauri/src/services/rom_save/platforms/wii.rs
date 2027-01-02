use std::{
    cell::Cell,
    fs,
    io::{self, Cursor},
    path::{Component, Path, PathBuf},
    time::SystemTime,
};

use async_trait::async_trait;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive};
use zip_extensions::deflate::zip_writer::zip_create_from_directory_with_options;

use crate::{
    enums::error::Error,
    models::rom::Rom,
    services::{
        app_settings::AppSettingsService,
        rom_save::{
            backend::{SaveBackend, SaveDeleteTarget, SaveWriteTarget},
            common::invalid_save_file,
            types::LocalSaveFile,
        },
    },
};

pub struct WiiSaveBackend;

#[async_trait]
impl SaveBackend for WiiSaveBackend {
    async fn read_local_save_file(&self, rom: &Rom) -> Result<LocalSaveFile, Error> {
        let (root, save_dir) = wii_save_root_and_dir(rom)?;
        prepare_wii_save_parent_directory(&root, &save_dir, false)?;
        let (bytes, updated_at) = zip_save_directory(&save_dir)?;

        Ok(LocalSaveFile {
            file_name: format!("{}.zip", rom.fs_name_no_ext.trim()),
            bytes,
            updated_at: updated_at.into(),
            screenshot_bytes: None,
        })
    }

    async fn write_local_save_file(
        &self,
        rom: &Rom,
        target: SaveWriteTarget<'_>,
        bytes: &[u8],
    ) -> Result<(), Error> {
        if !matches!(target, SaveWriteTarget::Wii) {
            return Err(invalid_save_file("Invalid save target for Wii backend."));
        }

        let (root, save_dir) = wii_save_root_and_dir(rom)?;
        prepare_wii_save_parent_directory(&root, &save_dir, true)?;
        replace_save_directory(&save_dir, bytes)
    }

    async fn delete_local_save_file(
        &self,
        rom: &Rom,
        target: SaveDeleteTarget<'_>,
    ) -> Result<(), Error> {
        if !matches!(target, SaveDeleteTarget::Wii) {
            return Err(invalid_save_file("Invalid save target for Wii backend."));
        }

        let (root, save_dir) = wii_save_root_and_dir(rom)?;
        match prepare_wii_save_parent_directory(&root, &save_dir, false) {
            Ok(()) => remove_save_directory(&save_dir),
            Err(Error::NotFound(_)) => Ok(()),
            Err(error) => Err(error),
        }
    }
}

fn wii_save_root_and_dir(rom: &Rom) -> Result<(PathBuf, PathBuf), Error> {
    let root = AppSettingsService::get_rom_save_dir("wii")?;
    let directory = wii_save_dir_in(
        &root,
        rom.save_target
            .as_deref()
            .ok_or_else(|| invalid_save_file("Wii ROM has no save target."))?,
    )?;
    Ok((root, directory))
}

fn wii_save_dir_in(root: &Path, target: &str) -> Result<PathBuf, Error> {
    let target = WiiSaveTarget::parse(target)?;

    Ok(root
        .join("User")
        .join("Wii")
        .join("title")
        .join(target.title_type)
        .join(target.title_id))
}

struct WiiSaveTarget {
    title_type: String,
    title_id: String,
}

impl WiiSaveTarget {
    fn parse(value: &str) -> Result<Self, Error> {
        let Some((title_type, title_id)) = value.split_once('/') else {
            return Err(invalid_save_target());
        };

        if title_id.contains('/')
            || !is_wii_title_id_component(title_type)
            || !is_wii_title_id_component(title_id)
        {
            return Err(invalid_save_target());
        }

        Ok(Self {
            title_type: title_type.to_ascii_lowercase(),
            title_id: title_id.to_ascii_lowercase(),
        })
    }
}

fn is_wii_title_id_component(component: &str) -> bool {
    component.len() == 8 && component.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn invalid_save_target() -> Error {
    invalid_save_file("Wii save target must contain exactly two eight-character hexadecimal IDs.")
}

fn prepare_wii_save_parent_directory(
    root: &Path,
    save_directory: &Path,
    should_create_directory: bool,
) -> Result<(), Error> {
    let parent = save_directory
        .parent()
        .ok_or_else(|| invalid_save_file("Invalid Wii save path."))?;
    let relative_parent = parent
        .strip_prefix(root)
        .map_err(|_| invalid_save_file("Invalid Wii save path."))?;

    if should_create_directory {
        fs::create_dir_all(root)?;
    }
    let root_metadata = match fs::symlink_metadata(root) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(Error::NotFound("Wii save directory not found.".to_string()));
        }
        Err(error) => return Err(error.into()),
    };
    if root_metadata.file_type().is_symlink() || !root_metadata.is_dir() {
        return Err(invalid_save_file(
            "Wii save root is not a regular directory.",
        ));
    }

    let mut current = root.to_path_buf();
    for component in relative_parent.components() {
        let Component::Normal(component) = component else {
            return Err(invalid_save_file("Invalid Wii save path."));
        };
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(invalid_save_file(
                    "Wii save path contains a non-directory component.",
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound && should_create_directory => {
                fs::create_dir(&current)?;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(Error::NotFound("Wii save directory not found.".to_string()));
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

fn zip_save_directory(directory: &Path) -> Result<(Vec<u8>, SystemTime), Error> {
    let metadata = match fs::symlink_metadata(directory) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(Error::NotFound("Wii save directory not found.".to_string()));
        }
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(invalid_save_file("Wii save target is not a directory."));
    }

    let temporary_directory = tempfile::tempdir()?;
    let archive_path = temporary_directory.path().join("wii-save.zip");
    let source_directory = directory.to_path_buf();
    let latest_modified = Cell::new(metadata.modified()?);
    let contains_file = Cell::new(false);
    zip_create_from_directory_with_options(&archive_path, &source_directory, |entry_path| {
        if let Ok(entry_metadata) = fs::metadata(entry_path) {
            contains_file.set(contains_file.get() || entry_metadata.is_file());
            if let Ok(modified) = entry_metadata.modified() {
                latest_modified.set(latest_modified.get().max(modified));
            }
        }
        SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)
    })
    .map_err(zip_error)?;

    if !contains_file.get() {
        return Err(Error::NotFound("Wii save directory is empty.".to_string()));
    }

    let archive = fs::read(archive_path)?;
    Ok((archive, latest_modified.get()))
}

fn replace_save_directory(directory: &Path, bytes: &[u8]) -> Result<(), Error> {
    let parent = directory
        .parent()
        .ok_or_else(|| invalid_save_file("Invalid Wii save path."))?;
    fs::create_dir_all(parent)?;

    let staging = tempfile::Builder::new()
        .prefix(".wii-save-sync-")
        .tempdir_in(parent)?;
    let staged_directory = staging.path().join("new");
    fs::create_dir(&staged_directory)?;
    extract_save_archive(bytes, &staged_directory)?;

    let backup_directory = staging.path().join("previous");
    let had_previous = match fs::symlink_metadata(directory) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(invalid_save_file(
                "Wii save target is not a regular directory.",
            ));
        }
        Ok(_) => {
            fs::rename(directory, &backup_directory)?;
            true
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error.into()),
    };

    if let Err(error) = fs::rename(&staged_directory, directory) {
        if had_previous {
            fs::rename(&backup_directory, directory).map_err(|rollback_error| {
                invalid_save_file(&format!(
                    "Could not install Wii save ({error}) or restore the previous save ({rollback_error})."
                ))
            })?;
        }
        return Err(error.into());
    }

    if had_previous {
        fs::remove_dir_all(backup_directory)?;
    }
    Ok(())
}

fn extract_save_archive(bytes: &[u8], destination: &Path) -> Result<(), Error> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(zip_error)?;
    archive.extract(destination).map_err(zip_error)?;
    if fs::read_dir(destination)?.next().is_none() {
        return Err(invalid_save_file(
            "Wii save archive contains no extractable entries.",
        ));
    }
    Ok(())
}

fn remove_save_directory(directory: &Path) -> Result<(), Error> {
    match fs::symlink_metadata(directory) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => Err(
            invalid_save_file("Wii save target is not a regular directory."),
        ),
        Ok(_) => fs::remove_dir_all(directory).map_err(Into::into),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn zip_error(error: zip::result::ZipError) -> Error {
    invalid_save_file(&format!("Invalid Wii save archive: {error}"))
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

    use super::{
        extract_save_archive, replace_save_directory, wii_save_dir_in, zip_save_directory,
    };

    #[test]
    fn builds_dolphin_wii_save_path_from_the_rom_metadata_target() {
        assert_eq!(
            wii_save_dir_in(
                Path::new("/home/user/Rommate/saves/wii"),
                "00010000/524D4850",
            )
            .unwrap(),
            Path::new("/home/user/Rommate/saves/wii/User/Wii/title/00010000/524d4850")
        );
    }

    #[test]
    fn rejects_unsafe_or_malformed_wii_save_targets() {
        for target in [
            "../524d4850",
            "/00010000/524d4850",
            "00010000/524d4850/extra",
            "0001000x/524d4850",
            "00010000\\524d4850",
        ] {
            assert!(wii_save_dir_in(Path::new("/saves/wii"), target).is_err());
        }
    }

    #[test]
    fn zips_and_restores_the_directory_contents() {
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("source");
        fs::create_dir_all(source.join("data")).unwrap();
        fs::write(source.join("banner.bin"), b"banner").unwrap();
        fs::write(source.join("data/progress.dat"), b"progress").unwrap();

        let (archive, _) = zip_save_directory(&source).unwrap();

        let restored = temporary.path().join("restored");
        fs::create_dir(&restored).unwrap();
        extract_save_archive(&archive, &restored).unwrap();
        assert_eq!(fs::read(restored.join("banner.bin")).unwrap(), b"banner");
        assert_eq!(
            fs::read(restored.join("data/progress.dat")).unwrap(),
            b"progress"
        );
    }

    #[test]
    fn restores_into_a_new_directory_and_replaces_an_existing_save() {
        let temporary = tempfile::tempdir().unwrap();
        let target = temporary.path().join("title/00010000/524d4850");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("old.dat"), b"old").unwrap();
        let archive = zip_archive(&[("data/new.dat", b"new")]);

        replace_save_directory(&target, &archive).unwrap();

        assert!(!target.join("old.dat").exists());
        assert_eq!(fs::read(target.join("data/new.dat")).unwrap(), b"new");
    }

    #[test]
    fn rejects_traversal_paths_without_writing_outside_the_staging_directory() {
        let temporary = tempfile::tempdir().unwrap();
        let target = temporary.path().join("target");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("existing.dat"), b"keep").unwrap();
        let archive = zip_archive(&[("../escape.dat", b"bad")]);

        assert!(replace_save_directory(&target, &archive).is_err());
        assert_eq!(fs::read(target.join("existing.dat")).unwrap(), b"keep");
        assert!(!temporary.path().join("escape.dat").exists());
    }

    #[test]
    fn missing_wii_save_directory_is_not_found() {
        let temporary = tempfile::tempdir().unwrap();
        let result = zip_save_directory(&temporary.path().join("missing"));
        assert!(matches!(
            result,
            Err(crate::enums::error::Error::NotFound(_))
        ));
    }

    fn zip_archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            writer
                .start_file(
                    *name,
                    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
                )
                .unwrap();
            std::io::Write::write_all(&mut writer, bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }
}
