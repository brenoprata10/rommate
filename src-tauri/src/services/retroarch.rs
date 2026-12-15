use std::{
    fs::{create_dir_all, read_to_string, File},
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;

use crate::services::file::FileService;
use crate::{
    dtos::save_sync::SaveSyncKind,
    enums::error::Error,
    services::{downloader::DownloaderService, rom::RomService, rom_save::RomSaveService},
};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RetroarchCore {
    BsnesHdBeta,
    Bsnes,
    Citra,
    Dolphin,
    Flycast,
    GenesisPlusGx,
    GenesisPlusGxWide,
    Pcsx,
    Melonds,
    Melondsds,
    Mgba,
    Mupen64plusNext,
    ParallelN64,
    Ppsspp,
    Snes9x,
    Vitaquake2Rogue,
    Vitaquake2Xatrix,
    Vitaquake2Zaero,
    Vitaquake2,
    Vitaquake3,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RetroarchRunner {
    FlatpakLinux,
    NativeLinux,
    NativeWindows,
    NativeMacOs,
}

impl RetroarchRunner {
    pub fn current() -> Result<Self, Error> {
        #[cfg(target_os = "linux")]
        {
            return Ok(Self::FlatpakLinux);
        }
        #[cfg(target_os = "windows")]
        {
            return Ok(Self::NativeWindows);
        }
        #[cfg(target_os = "macos")]
        {
            return Ok(Self::NativeMacOs);
        }
        #[allow(unreachable_code)]
        Err(Error::OSUnsupported())
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct RetroarchService {
    config_path: &'static str,
    cores_path: &'static str,
    core_filename: &'static str,
    state_path: &'static str,
    save_path: &'static str,
    core: RetroarchCore,
    runner: RetroarchRunner,
    rom_path: String,
    rom_id: i32,
    rommate_config_path: String,
    rom_platform_path: String,
}

impl RetroarchService {
    pub fn new(
        runner: RetroarchRunner,
        core: RetroarchCore,
        rom_path: String,
        rom_id: i32,
        rom_platform_path: String,
    ) -> Self {
        let rommate_config_path = format!(
            "{}/rommate-config.cfg",
            DownloaderService::get_config_path().expect("Config path must be available")
        );

        match runner {
            RetroarchRunner::FlatpakLinux => RetroarchService {
                config_path: "$HOME/.var/app/org.libretro.RetroArch/config/retroarch",
                cores_path: "/cores",
                state_path: "/states",
                save_path: "/saves",
                rom_path,
                rommate_config_path,
                rom_id,
                runner,
                rom_platform_path,
                core_filename: match core {
                    RetroarchCore::BsnesHdBeta => "bsnes_hd_beta_libretro.so",
                    RetroarchCore::Bsnes => "bsnes_libretro.so",
                    RetroarchCore::Citra => "citra_libretro.so",
                    RetroarchCore::Dolphin => "dolphin_libretro.so",
                    RetroarchCore::Flycast => "flycast_libretro.so",
                    RetroarchCore::GenesisPlusGx => "genesis_plus_gx_libretro.so",
                    RetroarchCore::GenesisPlusGxWide => "genesis_plus_gx_wide_libretro.so",
                    RetroarchCore::Pcsx => "pcsx_rearmed_libretro.so",
                    RetroarchCore::Melonds => "melonds_libretro.so",
                    RetroarchCore::Melondsds => "melondsds_libretro.so",
                    RetroarchCore::Mgba => "mgba_libretro.so",
                    RetroarchCore::Mupen64plusNext => "mupen64plus_next_libretro.so",
                    RetroarchCore::ParallelN64 => "parallel_n64_libretro.so",
                    RetroarchCore::Ppsspp => "ppsspp_libretro.so",
                    RetroarchCore::Snes9x => "snes9x_libretro.so",
                    RetroarchCore::Vitaquake2Rogue => "vitaquake2-rogue_libretro.so",
                    RetroarchCore::Vitaquake2Xatrix => "vitaquake2-xatrix_libretro.so",
                    RetroarchCore::Vitaquake2Zaero => "vitaquake2-zaero_libretro.so",
                    RetroarchCore::Vitaquake2 => "vitaquake2_libretro.so",
                    RetroarchCore::Vitaquake3 => "vitaquake3_libretro.so",
                },
                core,
            },
            RetroarchRunner::NativeLinux => RetroarchService {
                config_path: "$HOME/.config/retroarch",
                cores_path: "/cores",
                state_path: "/states",
                save_path: "/saves",
                rom_path,
                rommate_config_path,
                rom_id,
                runner,
                rom_platform_path,
                core_filename: match core {
                    RetroarchCore::BsnesHdBeta => "bsnes_hd_beta_libretro.so",
                    RetroarchCore::Bsnes => "bsnes_libretro.so",
                    RetroarchCore::Citra => "citra_libretro.so",
                    RetroarchCore::Dolphin => "dolphin_libretro.so",
                    RetroarchCore::Flycast => "flycast_libretro.so",
                    RetroarchCore::GenesisPlusGx => "genesis_plus_gx_libretro.so",
                    RetroarchCore::GenesisPlusGxWide => "genesis_plus_gx_wide_libretro.so",
                    RetroarchCore::Pcsx => "pcsx_rearmed_libretro.so",
                    RetroarchCore::Melonds => "melonds_libretro.so",
                    RetroarchCore::Melondsds => "melondsds_libretro.so",
                    RetroarchCore::Mgba => "mgba_libretro.so",
                    RetroarchCore::Mupen64plusNext => "mupen64plus_next_libretro.so",
                    RetroarchCore::ParallelN64 => "parallel_n64_libretro.so",
                    RetroarchCore::Ppsspp => "ppsspp_libretro.so",
                    RetroarchCore::Snes9x => "snes9x_libretro.so",
                    RetroarchCore::Vitaquake2Rogue => "vitaquake2-rogue_libretro.so",
                    RetroarchCore::Vitaquake2Xatrix => "vitaquake2-xatrix_libretro.so",
                    RetroarchCore::Vitaquake2Zaero => "vitaquake2-zaero_libretro.so",
                    RetroarchCore::Vitaquake2 => "vitaquake2_libretro.so",
                    RetroarchCore::Vitaquake3 => "vitaquake3_libretro.so",
                },
                core,
            },
            RetroarchRunner::NativeWindows => RetroarchService {
                config_path: "C:\\RetroArch-Win64",
                cores_path: "\\cores",
                state_path: "\\states",
                save_path: "\\saves",
                rom_path,
                rommate_config_path,
                rom_id,
                runner,
                rom_platform_path,
                core_filename: match core {
                    RetroarchCore::BsnesHdBeta => "bsnes_hd_beta_libretro.dll",
                    RetroarchCore::Bsnes => "bsnes_libretro.dll",
                    RetroarchCore::Citra => "citra_libretro.dll",
                    RetroarchCore::Dolphin => "dolphin_libretro.dll",
                    RetroarchCore::Flycast => "flycast_libretro.dll",
                    RetroarchCore::GenesisPlusGx => "genesis_plus_gx_libretro.dll",
                    RetroarchCore::GenesisPlusGxWide => "genesis_plus_gx_wide_libretro.dll",
                    RetroarchCore::Pcsx => "pcsx_rearmed_libretro.dll",
                    RetroarchCore::Melonds => "melonds_libretro.dll",
                    RetroarchCore::Melondsds => "melondsds_libretro.dll",
                    RetroarchCore::Mgba => "mgba_libretro.dll",
                    RetroarchCore::Mupen64plusNext => "mupen64plus_next_libretro.dll",
                    RetroarchCore::ParallelN64 => "parallel_n64_libretro.dll",
                    RetroarchCore::Ppsspp => "ppsspp_libretro.dll",
                    RetroarchCore::Snes9x => "snes9x_libretro.dll",
                    RetroarchCore::Vitaquake2Rogue => "vitaquake2-rogue_libretro.dll",
                    RetroarchCore::Vitaquake2Xatrix => "vitaquake2-xatrix_libretro.dll",
                    RetroarchCore::Vitaquake2Zaero => "vitaquake2-zaero_libretro.dll",
                    RetroarchCore::Vitaquake2 => "vitaquake2_libretro.dll",
                    RetroarchCore::Vitaquake3 => "vitaquake3_libretro.dll",
                },
                core,
            },
            RetroarchRunner::NativeMacOs => RetroarchService {
                config_path: "$HOME/Library/Application Support/RetroArch",
                cores_path: "/cores",
                state_path: "/states",
                save_path: "/saves",
                rom_path,
                rom_id,
                rommate_config_path,
                runner,
                rom_platform_path,
                core_filename: match core {
                    RetroarchCore::BsnesHdBeta => "bsnes_hd_beta_libretro.dylib",
                    RetroarchCore::Bsnes => "bsnes_libretro.dylib",
                    RetroarchCore::Citra => "citra_libretro.dylib",
                    RetroarchCore::Dolphin => "dolphin_libretro.dylib",
                    RetroarchCore::Flycast => "flycast_libretro.dylib",
                    RetroarchCore::GenesisPlusGx => "genesis_plus_gx_libretro.dylib",
                    RetroarchCore::GenesisPlusGxWide => "genesis_plus_gx_wide_libretro.dylib",
                    RetroarchCore::Pcsx => "pcsx_rearmed_libretro.dylib",
                    RetroarchCore::Melonds => "melonds_libretro.dylib",
                    RetroarchCore::Melondsds => "melondsds_libretro.dylib",
                    RetroarchCore::Mgba => "mgba_libretro.dylib",
                    RetroarchCore::Mupen64plusNext => "mupen64plus_next_libretro.dylib",
                    RetroarchCore::ParallelN64 => "parallel_n64_libretro.dylib",
                    RetroarchCore::Ppsspp => "ppsspp_libretro.dylib",
                    RetroarchCore::Snes9x => "snes9x_libretro.dylib",
                    RetroarchCore::Vitaquake2Rogue => "vitaquake2-rogue_libretro.dylib",
                    RetroarchCore::Vitaquake2Xatrix => "vitaquake2-xatrix_libretro.dylib",
                    RetroarchCore::Vitaquake2Zaero => "vitaquake2-zaero_libretro.dylib",
                    RetroarchCore::Vitaquake2 => "vitaquake2_libretro.dylib",
                    RetroarchCore::Vitaquake3 => "vitaquake3_libretro.dylib",
                },
                core,
            },
        }
    }

    fn config_directory(&self) -> PathBuf {
        if let Some(relative_path) = self.config_path.strip_prefix("$HOME/") {
            return dirs::home_dir().unwrap_or_default().join(relative_path);
        }

        PathBuf::from(self.config_path)
    }

    fn core_directory(&self) -> PathBuf {
        let config_directory = self.config_directory();
        let config_contents = read_to_string(config_directory.join("retroarch.cfg")).ok();
        resolve_core_directory(
            &config_directory,
            self.cores_path,
            config_contents.as_deref(),
            dirs::home_dir().as_deref(),
        )
    }

    fn emulator_executable(&self) -> PathBuf {
        match self.runner {
            RetroarchRunner::FlatpakLinux => PathBuf::from("flatpak"),
            RetroarchRunner::NativeWindows => Path::new(self.config_path).join("retroarch.exe"),
            RetroarchRunner::NativeMacOs => {
                PathBuf::from("/Applications/RetroArch.app/Contents/MacOS/RetroArch")
            }
            RetroarchRunner::NativeLinux => PathBuf::from("retroarch"),
        }
    }

    fn check_core_installed(&self) -> Result<(), Error> {
        require_core_installed(
            self.core_directory().join(self.core_filename).is_file(),
            &self.core,
        )
    }

    async fn create_config_file(&self) -> Result<(), Error> {
        // Create directories path if it does not exist
        create_dir_all(DownloaderService::get_config_path()?)?;

        let mut file = File::create(&self.rommate_config_path)?;

        let platform_path = &self.rom_platform_path;
        let save_download_path = DownloaderService::get_rom_save_dir(platform_path)?;
        let state_download_path = DownloaderService::get_rom_state_dir(platform_path)?;

        file.write_all(
            format!(
                "
                savefile_directory = \"{save_download_path}\"
                savestate_directory = \"{state_download_path}\"
                sort_savefiles_enable = \"false\"
                sort_savestates_enable = \"false\"
                savestate_thumbnail_enable = \"true\"
                savestate_auto_save = \"true\"
                autosave_interval = \"0\"
                video_screenshot_show_message = \"false\"
            "
            )
            .as_bytes(),
        )?;

        Ok(())
    }

    pub async fn upload_local_save_file(app_handle: &AppHandle, rom_id: i32) -> Result<(), Error> {
        let rom = RomService::get_rom_by_id(app_handle, rom_id).await?;

        let local_save_file = FileService::open_by_stem(
            &rom.fs_name_no_ext,
            ".srm",
            &DownloaderService::get_rom_save_dir(&rom.platform_fs_slug)?,
        )
        .await
        .ok();

        if let Some(local_save_file) = local_save_file {
            let local_save_screenshot = FileService::open_by_stem(
                &rom.fs_name_no_ext,
                ".png",
                &DownloaderService::get_rom_state_dir(&rom.platform_fs_slug)?,
            )
            .await
            .ok();

            RomSaveService::upload_save_file(
                app_handle,
                rom_id,
                local_save_file,
                local_save_screenshot,
            )
            .await?;

            println!("uploaded successfully");

            return Ok(());
        }

        println!("Could not find save file: {}", &rom.fs_name_no_ext);
        Ok(())
    }

    pub async fn play(&self, app_handle: &AppHandle) -> Result<(), Error> {
        self.check_core_installed()?;
        let executable = self.emulator_executable();
        self.create_config_file().await?;

        create_dir_all(DownloaderService::get_rom_save_dir(
            &self.rom_platform_path,
        )?)?;
        create_dir_all(DownloaderService::get_rom_state_dir(
            &self.rom_platform_path,
        )?)?;

        if let SaveSyncKind::MissingLocalFile =
            RomSaveService::check_save_sync(app_handle, self.rom_id)
                .await?
                .kind
        {
            RomSaveService::download_most_recent_save_file(app_handle, self.rom_id).await?
        };

        let download_dir = DownloaderService::get_roms_download_path()?;
        let shell = app_handle.shell();
        let executable = executable.to_string_lossy().to_string();
        let command = match self.runner {
            RetroarchRunner::FlatpakLinux => shell.command(&executable).args([
                "run",
                "org.libretro.RetroArch",
                "--fullscreen",
                "--appendconfig",
                &self.rommate_config_path,
                "-L",
                self.core_filename,
                format!("{download_dir}{}", self.rom_path).as_str(),
            ]),
            RetroarchRunner::NativeWindows => shell.command(&executable).args([
                "--fullscreen",
                "--appendconfig",
                &self.rommate_config_path,
                "-L",
                self.core_filename,
                format!("{download_dir}{}", self.rom_path.replace("/", "\\")).as_str(),
            ]),
            RetroarchRunner::NativeMacOs | RetroarchRunner::NativeLinux => {
                shell.command(&executable).args([
                    "--fullscreen",
                    "--appendconfig",
                    &self.rommate_config_path,
                    "-L",
                    self.core_filename,
                    format!("{download_dir}{}", self.rom_path).as_str(),
                ])
            }
        };

        let output = match command.output().await {
            Ok(output) => Ok(output),
            Err(e) => Err(Error::InternalServer(e.to_string())),
        }?;

        if !output.status.success() {
            return Err(Error::RetroarchLaunchFailed);
        }

        println!("Trying to upload save...");
        RetroarchService::upload_local_save_file(app_handle, self.rom_id).await?;

        Ok(())
    }
}

fn require_core_installed(installed: bool, core: &RetroarchCore) -> Result<(), Error> {
    if installed {
        Ok(())
    } else {
        Err(Error::RetroarchCoreMissing(format!("{core:?}")))
    }
}

fn resolve_core_directory(
    config_directory: &Path,
    default_core_directory: &str,
    config_contents: Option<&str>,
    home_directory: Option<&Path>,
) -> PathBuf {
    let configured_directory = config_contents.and_then(|contents| {
        contents.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            if key.trim() != "libretro_directory" {
                return None;
            }

            let value = value.trim().trim_matches('"').trim();
            (!value.is_empty()).then_some(value)
        })
    });

    let Some(directory) = configured_directory else {
        return config_directory.join(default_core_directory.trim_start_matches(['/', '\\']));
    };

    let home_relative = directory
        .strip_prefix("$HOME/")
        .or_else(|| directory.strip_prefix("~/"));
    if let Some(relative_path) = home_relative {
        return home_directory
            .unwrap_or_else(|| Path::new(""))
            .join(relative_path);
    }
    if directory == "$HOME" || directory == "~" {
        return home_directory
            .unwrap_or_else(|| Path::new(""))
            .to_path_buf();
    }

    let path = PathBuf::from(directory);
    if path.is_absolute() {
        path
    } else {
        config_directory.join(path)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use tempfile::tempdir;

    use super::{require_core_installed, resolve_core_directory, RetroarchCore};

    #[test]
    fn uses_the_core_directory_from_retroarch_config() {
        let temporary_directory = tempdir().unwrap();
        let config_directory = temporary_directory.path().join("config");
        let configured_directory = temporary_directory.path().join("custom-cores");
        let config_contents = format!(
            "libretro_directory = \"{}\"",
            configured_directory.display()
        );

        assert_eq!(
            resolve_core_directory(
                &config_directory,
                "/cores",
                Some(&config_contents),
                Some(temporary_directory.path()),
            ),
            configured_directory
        );
    }

    #[test]
    fn expands_home_paths_from_retroarch_config() {
        let temporary_directory = tempdir().unwrap();
        let config_directory = temporary_directory.path().join("config");

        assert_eq!(
            resolve_core_directory(
                &config_directory,
                "/cores",
                Some("libretro_directory = \"$HOME/custom-cores\""),
                Some(temporary_directory.path()),
            ),
            temporary_directory.path().join("custom-cores")
        );
    }

    #[test]
    fn uses_the_default_core_directory_when_unconfigured() {
        let config_directory = Path::new("/user/retroarch");

        assert_eq!(
            resolve_core_directory(config_directory, "/cores", None, None),
            config_directory.join("cores")
        );
    }

    #[test]
    fn reports_the_selected_core_when_it_is_missing() {
        assert!(matches!(
            require_core_installed(false, &RetroarchCore::Flycast),
            Err(crate::enums::error::Error::RetroarchCoreMissing(core))
                if core == "Flycast"
        ));
        assert!(require_core_installed(true, &RetroarchCore::Flycast).is_ok());
    }
}
