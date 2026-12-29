use std::path::PathBuf;

use crate::enums::error::Error;

pub struct ConfigService {}

impl ConfigService {
    pub fn get_root_dir() -> Result<PathBuf, Error> {
        dirs::home_dir()
            .map(|home_dir| home_dir.join("Rommate"))
            .ok_or_else(|| Error::InternalServer("Could not retrieve home folder.".to_string()))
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
}

#[cfg(test)]
mod tests {
    use super::ConfigService;

    #[test]
    fn path_helpers_keep_existing_rommate_layout() {
        let root = ConfigService::get_root_dir().unwrap();

        assert_eq!(root.file_name().unwrap(), "Rommate");
        assert_eq!(
            ConfigService::get_config_dir().unwrap(),
            root.join("config")
        );
        assert_eq!(
            ConfigService::get_rom_save_dir("ngc").unwrap(),
            root.join("saves").join("ngc")
        );
        assert_eq!(
            ConfigService::get_rom_state_dir("ngc").unwrap(),
            root.join("states").join("ngc")
        );
        assert_eq!(ConfigService::get_roms_dir().unwrap(), root.join("roms"));
    }
}
