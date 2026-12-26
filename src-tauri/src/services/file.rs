use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::{
    env,
    path::{Component, Path, PathBuf},
    process::Command,
};

use crate::enums::error::Error;

use super::downloader::DownloaderService;

pub struct FileService {}

impl FileService {
    pub async fn is_downloaded(
        file_name: String,
        platform_slug: String,
        is_multi_file: bool,
    ) -> Result<bool, Error> {
        let download_directory = PathBuf::from(DownloaderService::get_roms_download_path()?);
        is_downloaded_rom_from(
            &download_directory,
            &platform_slug,
            &file_name,
            is_multi_file,
        )
    }

    pub fn delete_downloaded_rom(
        file_name: String,
        platform_slug: String,
        is_multi_file: bool,
    ) -> Result<(), Error> {
        let download_directory = PathBuf::from(DownloaderService::get_roms_download_path()?);
        delete_downloaded_rom_from(
            &download_directory,
            &platform_slug,
            &file_name,
            is_multi_file,
        )
    }

    pub fn open_directory(path: String) -> Result<(), Error> {
        let os = env::consts::OS;

        match os {
            "windows" => {
                Command::new("explorer")
                    .arg(path.replace("/", "\\"))
                    .spawn()?;
            }
            "macos" => {
                Command::new("open").arg(path).spawn()?;
            }
            "linux" => {
                return open_linux_directory(&path);
            }
            _ => {
                return Err(Error::OSUnsupported());
            }
        }
        Ok(())
    }

    pub fn open_download_directory(platform_slug: Option<String>) -> Result<(), Error> {
        let mut download_path = DownloaderService::get_roms_download_path()?;
        if let Some(platform_slug) = platform_slug {
            download_path.push_str(format!("/{platform_slug}").as_str());
        }

        FileService::open_directory(download_path)?;
        Ok(())
    }

    pub async fn open_by_stem(
        stem: &str,
        suffix: &str,
        dir_path: &str,
    ) -> Result<(File, PathBuf), Error> {
        let exact_path = PathBuf::from(dir_path).join(format!("{stem}{suffix}"));
        match File::open(&exact_path) {
            Ok(file) => return Ok((file, exact_path)),
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
            Err(_) => {}
        }

        for entry in fs::read_dir(dir_path)? {
            let entry = entry?;
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with(stem) && name.ends_with(suffix) {
                    return Ok((File::open(entry.path())?, entry.path()));
                }
            }
        }
        Err(Error::NotFound("File not found.".to_string()))
    }

    pub fn read_file_to_buffer(file: File) -> Result<Vec<u8>, Error> {
        let mut content = Vec::new();
        let mut reader = BufReader::new(file);
        reader.read_to_end(&mut content)?;

        Ok(content)
    }
}

fn open_linux_directory(path: &str) -> Result<(), Error> {
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let is_kde = env::var_os("KDE_FULL_SESSION").is_some()
        || desktop
            .split(':')
            .any(|name| name.eq_ignore_ascii_case("kde"));
    let mut openers = Vec::new();

    if is_kde {
        openers.extend([("kioclient6", "exec"), ("kioclient5", "exec")]);
    }
    openers.extend([("xdg-open", ""), ("gio", "open")]);

    for (program, action) in openers {
        let mut command = linux_opener_command(program);
        if !action.is_empty() {
            command.arg(action);
        }
        match command.arg(path).status() {
            Ok(status) if status.success() => return Ok(()),
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => {}
        }
    }

    Err(Error::InternalServer(
        "Could not open directory with an available Linux file manager.".to_string(),
    ))
}

fn linux_opener_command(program: &str) -> Command {
    // AppImages add their bundled libraries to LD_LIBRARY_PATH. Don't leak that
    // into host desktop tools, which may require newer system library versions.
    let mut command = Command::new(program);
    command.env_remove("LD_LIBRARY_PATH");
    command
}

fn delete_downloaded_rom_from(
    download_directory: &Path,
    platform_slug: &str,
    file_name: &str,
    is_multi_file: bool,
) -> Result<(), Error> {
    validate_path_component(platform_slug)?;
    validate_path_component(file_name)?;

    let Some((resolved_download_root, resolved_platform_directory)) =
        resolve_platform_download_directory(download_directory, platform_slug)?
    else {
        return Ok(());
    };

    let extracted_directory = if is_multi_file {
        extracted_multi_file_directory(file_name)
    } else {
        None
    };
    remove_downloaded_entry(
        &resolved_platform_directory,
        &resolved_download_root,
        file_name,
        extracted_directory
            .is_none()
            .then_some(DownloadPathKind::File),
    )?;
    if let Some(extracted_directory) = extracted_directory {
        remove_downloaded_entry(
            &resolved_platform_directory,
            &resolved_download_root,
            extracted_directory,
            Some(DownloadPathKind::Directory),
        )?;
    }

    Ok(())
}

fn remove_downloaded_entry(
    platform_directory: &Path,
    resolved_download_root: &Path,
    entry_name: &str,
    kind: Option<DownloadPathKind>,
) -> Result<(), Error> {
    let path = platform_directory.join(entry_name);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() {
        return Err(invalid_download_path());
    }

    let entry_kind = if metadata.is_file() {
        DownloadPathKind::File
    } else if metadata.is_dir() {
        DownloadPathKind::Directory
    } else {
        return Err(invalid_download_path());
    };
    if kind.is_some_and(|expected| expected != entry_kind) {
        return Err(invalid_download_path());
    }
    let Some(resolved_path) =
        resolve_download_path(&path, Some(resolved_download_root), entry_kind)?
    else {
        return Ok(());
    };

    let result = match entry_kind {
        DownloadPathKind::File => fs::remove_file(resolved_path),
        DownloadPathKind::Directory => fs::remove_dir_all(resolved_path),
    };
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn is_downloaded_rom_from(
    download_directory: &Path,
    platform_slug: &str,
    file_name: &str,
    is_multi_file: bool,
) -> Result<bool, Error> {
    validate_path_component(platform_slug)?;
    validate_path_component(file_name)?;

    let Some((resolved_download_root, resolved_platform_directory)) =
        resolve_platform_download_directory(download_directory, platform_slug)?
    else {
        return Ok(false);
    };

    is_downloaded_rom_in_platform(
        &resolved_platform_directory,
        &resolved_download_root,
        file_name,
        is_multi_file,
    )
}

fn resolve_platform_download_directory(
    download_directory: &Path,
    platform_slug: &str,
) -> Result<Option<(PathBuf, PathBuf)>, Error> {
    let Some(resolved_download_root) =
        resolve_download_path(download_directory, None, DownloadPathKind::Directory)?
    else {
        return Ok(None);
    };
    let Some(resolved_platform_directory) = resolve_download_path(
        &download_directory.join(platform_slug),
        Some(&resolved_download_root),
        DownloadPathKind::Directory,
    )?
    else {
        return Ok(None);
    };

    Ok(Some((resolved_download_root, resolved_platform_directory)))
}

fn is_downloaded_rom_in_platform(
    platform_directory: &Path,
    resolved_download_root: &Path,
    file_name: &str,
    is_multi_file: bool,
) -> Result<bool, Error> {
    if downloaded_entry_exists(platform_directory, resolved_download_root, file_name)? {
        return Ok(true);
    }

    if !is_multi_file {
        return Ok(false);
    }

    let Some(extracted_directory) = extracted_multi_file_directory(file_name) else {
        return Ok(false);
    };

    downloaded_entry_is_directory(
        platform_directory,
        resolved_download_root,
        extracted_directory,
    )
}

fn extracted_multi_file_directory(file_name: &str) -> Option<&str> {
    let archive_path = Path::new(file_name);
    let extension = archive_path.extension()?.to_str()?;
    if !extension.eq_ignore_ascii_case("zip") {
        return None;
    }

    archive_path.file_stem()?.to_str()
}

fn downloaded_entry_exists(
    platform_directory: &Path,
    resolved_download_root: &Path,
    entry_name: &str,
) -> Result<bool, Error> {
    let path = platform_directory.join(entry_name);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    };

    if metadata.file_type().is_symlink() {
        return Err(invalid_download_path());
    }

    let kind = if metadata.is_file() {
        DownloadPathKind::File
    } else if metadata.is_dir() {
        DownloadPathKind::Directory
    } else {
        return Ok(false);
    };

    Ok(resolve_download_path(&path, Some(resolved_download_root), kind)?.is_some())
}

fn downloaded_entry_is_directory(
    platform_directory: &Path,
    resolved_download_root: &Path,
    entry_name: &str,
) -> Result<bool, Error> {
    let path = platform_directory.join(entry_name);
    let Some(resolved_path) = resolve_download_path(
        &path,
        Some(resolved_download_root),
        DownloadPathKind::Directory,
    )?
    else {
        return Ok(false);
    };

    Ok(resolved_path.is_dir())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DownloadPathKind {
    Directory,
    File,
}

fn resolve_download_path(
    path: &Path,
    resolved_download_root: Option<&Path>,
    kind: DownloadPathKind,
) -> Result<Option<PathBuf>, Error> {
    let metadata = match resolved_download_root {
        Some(_) => fs::symlink_metadata(path),
        None => fs::metadata(path),
    };
    let metadata = match metadata {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };

    if resolved_download_root.is_some() && metadata.file_type().is_symlink() {
        return Err(invalid_download_path());
    }
    match kind {
        DownloadPathKind::Directory if !metadata.is_dir() => {
            return Err(invalid_download_path());
        }
        DownloadPathKind::File if !metadata.is_file() => {
            return Err(invalid_download_path());
        }
        _ => {}
    }

    let resolved_path = path.canonicalize()?;
    if let Some(resolved_download_root) = resolved_download_root {
        if !resolved_path.starts_with(resolved_download_root) {
            return Err(invalid_download_path());
        }
    }

    Ok(Some(resolved_path))
}

fn validate_path_component(value: &str) -> Result<(), Error> {
    let mut components = Path::new(value).components();
    if value.is_empty()
        || value.contains('/')
        || value.contains('\\')
        || !matches!(components.next(), Some(Component::Normal(_)))
        || components.next().is_some()
    {
        return Err(invalid_download_path());
    }

    Ok(())
}

fn invalid_download_path() -> Error {
    Error::InternalServer("Invalid downloaded ROM path.".to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::{delete_downloaded_rom_from, is_downloaded_rom_from, linux_opener_command};

    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    #[test]
    fn linux_opener_does_not_inherit_appimage_library_path() {
        let command = linux_opener_command("xdg-open");

        assert!(command
            .get_envs()
            .any(|(key, value)| key == "LD_LIBRARY_PATH" && value.is_none()));
    }

    #[test]
    fn removes_only_the_requested_rom_file() {
        let temp = tempdir().unwrap();
        let platform = temp.path().join("snes");
        fs::create_dir(&platform).unwrap();
        let rom = platform.join("game.sfc");
        let other = platform.join("other.sfc");
        fs::write(&rom, b"rom").unwrap();
        fs::write(&other, b"other").unwrap();

        delete_downloaded_rom_from(temp.path(), "snes", "game.sfc", false).unwrap();

        assert!(!rom.exists());
        assert!(other.exists());
    }

    #[test]
    fn treats_a_missing_file_or_platform_directory_as_already_deleted() {
        let temp = tempdir().unwrap();

        delete_downloaded_rom_from(temp.path(), "snes", "game.sfc", false).unwrap();

        fs::create_dir(temp.path().join("snes")).unwrap();
        delete_downloaded_rom_from(temp.path(), "snes", "game.sfc", false).unwrap();
    }

    #[test]
    fn removes_multi_file_archive_and_extracted_directory() {
        let temp = tempdir().unwrap();
        let platform = temp.path().join("gamecube");
        let extracted_directory = platform.join("The Third Age");
        fs::create_dir_all(extracted_directory.join("disc")).unwrap();
        let archive = platform.join("The Third Age.zip");
        let disc = extracted_directory.join("disc/1.iso");
        let other = platform.join("other.zip");
        fs::write(&archive, b"archive").unwrap();
        fs::write(&disc, b"disc").unwrap();
        fs::write(&other, b"other").unwrap();

        delete_downloaded_rom_from(temp.path(), "gamecube", "The Third Age.zip", true).unwrap();

        assert!(!archive.exists());
        assert!(!extracted_directory.exists());
        assert!(other.exists());
    }

    #[test]
    fn single_file_zip_deletion_does_not_remove_a_same_stem_directory() {
        let temp = tempdir().unwrap();
        let platform = temp.path().join("gamecube");
        let extracted_directory = platform.join("The Third Age");
        fs::create_dir_all(&extracted_directory).unwrap();
        let archive = platform.join("The Third Age.zip");
        fs::write(&archive, b"archive").unwrap();

        delete_downloaded_rom_from(temp.path(), "gamecube", "The Third Age.zip", false).unwrap();

        assert!(!archive.exists());
        assert!(extracted_directory.exists());
    }

    #[test]
    fn recognizes_an_extracted_multi_file_rom_after_its_archive_is_removed() {
        let temp = tempdir().unwrap();
        let platform = temp.path().join("gamecube");
        fs::create_dir_all(platform.join("The Third Age")).unwrap();

        assert!(
            is_downloaded_rom_from(temp.path(), "gamecube", "The Third Age.zip", true).unwrap()
        );
    }

    #[test]
    fn recognizes_a_multi_file_zip_archive() {
        let temp = tempdir().unwrap();
        let platform = temp.path().join("gamecube");
        fs::create_dir_all(&platform).unwrap();
        fs::write(platform.join("The Third Age.zip"), b"archive").unwrap();

        assert!(
            is_downloaded_rom_from(temp.path(), "gamecube", "The Third Age.zip", true).unwrap()
        );
    }

    #[test]
    fn does_not_treat_a_single_file_archive_stem_directory_as_downloaded() {
        let temp = tempdir().unwrap();
        let platform = temp.path().join("gamecube");
        fs::create_dir_all(platform.join("The Third Age")).unwrap();

        assert!(
            !is_downloaded_rom_from(temp.path(), "gamecube", "The Third Age.zip", false).unwrap()
        );
    }

    #[test]
    fn rejects_path_components_that_could_escape_the_download_directory() {
        let temp = tempdir().unwrap();

        assert!(delete_downloaded_rom_from(temp.path(), "../outside", "game.sfc", false).is_err());
        assert!(delete_downloaded_rom_from(temp.path(), "snes", "../outside", false).is_err());
        assert!(delete_downloaded_rom_from(temp.path(), "snes", "/outside", false).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_platform_directory_symlinked_outside_the_download_directory() {
        let temp = tempdir().unwrap();
        let outside = temp.path().join("outside");
        let downloads = temp.path().join("downloads");
        fs::create_dir(&outside).unwrap();
        fs::create_dir(&downloads).unwrap();
        let rom = outside.join("game.sfc");
        fs::write(&rom, b"rom").unwrap();
        symlink(&outside, downloads.join("snes")).unwrap();

        assert!(delete_downloaded_rom_from(&downloads, "snes", "game.sfc", false).is_err());
        assert!(rom.exists());
    }
}
