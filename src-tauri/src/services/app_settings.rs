use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{OnceLock, RwLock},
};

use tauri::{ipc::Channel, AppHandle};
use tauri_plugin_store::StoreExt;

use crate::enums::{app_settings_event::AppSettingsEvent, error::Error};

const STORE_FILE: &str = "app-settings.json";
const DOWNLOAD_PATH_KEY: &str = "downloadPath";

pub struct AppSettingsService {}

static ROOT_DIR: OnceLock<RwLock<Option<PathBuf>>> = OnceLock::new();

impl AppSettingsService {
    pub fn initialize_store(app: &AppHandle) -> Result<(), Error> {
        Self::get_download_path(app)?;
        Ok(())
    }

    pub fn get_root_dir() -> Result<PathBuf, Error> {
        if let Some(root) = ROOT_DIR
            .get_or_init(|| RwLock::new(None))
            .read()
            .unwrap()
            .clone()
        {
            return Ok(root);
        }
        dirs::home_dir()
            .map(|home_dir| home_dir.join("Rommate"))
            .ok_or_else(|| Error::InternalServer("Could not retrieve home folder.".to_string()))
    }

    fn cache_root_dir(path: PathBuf) {
        *ROOT_DIR.get_or_init(|| RwLock::new(None)).write().unwrap() = Some(path);
    }

    pub fn get_config_dir() -> Result<PathBuf, Error> {
        Ok(Self::get_root_dir()?.join("config"))
    }

    pub fn get_saves_dir() -> Result<PathBuf, Error> {
        Ok(Self::get_root_dir()?.join("saves"))
    }

    pub fn get_rom_save_dir(platform_fs_slug: &str) -> Result<PathBuf, Error> {
        Ok(Self::get_saves_dir()?.join(platform_fs_slug))
    }

    pub fn get_states_dir() -> Result<PathBuf, Error> {
        Ok(Self::get_root_dir()?.join("states"))
    }

    pub fn get_rom_state_dir(platform_fs_slug: &str) -> Result<PathBuf, Error> {
        Ok(Self::get_states_dir()?.join(platform_fs_slug))
    }

    pub fn get_roms_dir() -> Result<PathBuf, Error> {
        Ok(Self::get_root_dir()?.join("roms"))
    }

    pub fn get_download_path(app: &AppHandle) -> Result<String, Error> {
        let store = app.store(STORE_FILE)?;
        let path = store
            .get(DOWNLOAD_PATH_KEY)
            .and_then(|value| value.as_str().map(PathBuf::from))
            .unwrap_or(Self::get_root_dir()?);
        Self::cache_root_dir(path.clone());
        Ok(path.to_string_lossy().into_owned())
    }

    pub fn set_download_path(
        app: &AppHandle,
        path: String,
        on_event: Channel<AppSettingsEvent>,
    ) -> Result<(), Error> {
        let new_root = PathBuf::from(&path).canonicalize().or_else(|error| {
            if error.kind() == std::io::ErrorKind::NotFound && PathBuf::from(&path).is_absolute() {
                Ok(PathBuf::from(&path))
            } else {
                Err(error)
            }
        })?;
        let old_root = Self::get_root_dir()?;
        if old_root == new_root {
            return Ok(());
        }
        if new_root.starts_with(&old_root) || old_root.starts_with(&new_root) {
            return Err(Error::InternalServer(
                "The new download path cannot contain or be inside the current data folder.".into(),
            ));
        }
        if new_root.exists() {
            return Err(Error::InternalServer(
                "The new download path already exists.".into(),
            ));
        }

        if old_root.exists() {
            let total_bytes = directory_size(&old_root)?;
            on_event
                .send(AppSettingsEvent::Moving {
                    from: old_root.to_string_lossy().into_owned(),
                    to: new_root.to_string_lossy().into_owned(),
                })
                .map_err(|error| Error::InternalServer(error.to_string()))?;
            if let Some(parent) = new_root.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::create_dir(&new_root)?;
            on_event
                .send(AppSettingsEvent::Progress {
                    completed_bytes: 0,
                    total_bytes,
                })
                .map_err(|error| Error::InternalServer(error.to_string()))?;
            let mut completed_bytes = 0;
            if let Err(error) = copy_directory(
                &old_root,
                &new_root,
                &mut completed_bytes,
                total_bytes,
                &on_event,
            ) {
                let _ = fs::remove_dir_all(&new_root);
                return Err(error);
            }
        }

        let store = app.store(STORE_FILE)?;
        store.set(DOWNLOAD_PATH_KEY, new_root.to_string_lossy().into_owned());
        store.save()?;
        if old_root.exists() {
            fs::remove_dir_all(&old_root)?;
        }
        Self::cache_root_dir(new_root.clone());
        let _ = on_event.send(AppSettingsEvent::Finished {
            path: new_root.to_string_lossy().into_owned(),
        });
        Ok(())
    }
}

fn directory_size(path: &Path) -> Result<u64, Error> {
    let mut total = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            return Err(Error::InternalServer(format!(
                "Cannot move data folder containing symlink: {}",
                entry.path().display()
            )));
        }
        if file_type.is_dir() {
            total += directory_size(&entry.path())?;
        } else if file_type.is_file() {
            total += entry.metadata()?.len();
        }
    }
    Ok(total)
}

fn copy_directory(
    source: &Path,
    destination: &Path,
    completed_bytes: &mut u64,
    total_bytes: u64,
    on_event: &Channel<AppSettingsEvent>,
) -> Result<(), Error> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            fs::create_dir(&destination_path)?;
            copy_directory(
                &source_path,
                &destination_path,
                completed_bytes,
                total_bytes,
                on_event,
            )?;
        } else if file_type.is_file() {
            copy_file_with_progress(
                &source_path,
                &destination_path,
                completed_bytes,
                total_bytes,
                on_event,
            )?;
        }
    }
    Ok(())
}

fn copy_file_with_progress(
    source: &Path,
    destination: &Path,
    completed_bytes: &mut u64,
    total_bytes: u64,
    on_event: &Channel<AppSettingsEvent>,
) -> Result<(), Error> {
    let mut input = File::open(source)?;
    let mut output = File::create(destination)?;
    let mut buffer = [0; 1024 * 1024];
    loop {
        let bytes_read = input.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        output.write_all(&buffer[..bytes_read])?;
        *completed_bytes += bytes_read as u64;
        on_event
            .send(AppSettingsEvent::Progress {
                completed_bytes: *completed_bytes,
                total_bytes,
            })
            .map_err(|error| Error::InternalServer(error.to_string()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::AppSettingsService;

    #[test]
    fn path_helpers_keep_existing_rommate_layout() {
        let root = AppSettingsService::get_root_dir().unwrap();

        assert_eq!(root.file_name().unwrap(), "Rommate");
        assert_eq!(
            AppSettingsService::get_config_dir().unwrap(),
            root.join("config")
        );
        assert_eq!(
            AppSettingsService::get_rom_save_dir("ngc").unwrap(),
            root.join("saves").join("ngc")
        );
        assert_eq!(
            AppSettingsService::get_rom_state_dir("ngc").unwrap(),
            root.join("states").join("ngc")
        );
        assert_eq!(
            AppSettingsService::get_roms_dir().unwrap(),
            root.join("roms")
        );
    }
}
