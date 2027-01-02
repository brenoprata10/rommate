use std::{
    fs::{create_dir_all, read_to_string, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;

use crate::{enums::error::Error, services::app_settings::AppSettingsService};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RetroarchCore {
    #[serde(rename = "bsnes_hd_beta")]
    BsnesHdBeta,
    Bsnes,
    Citra,
    Dolphin,
    Flycast,
    #[serde(rename = "genesis_plus_gx")]
    GenesisPlusGx,
    #[serde(rename = "genesis_plus_gx_wide")]
    GenesisPlusGxWide,
    #[serde(rename = "pcsx_rearmed")]
    Pcsx,
    Lrps2,
    Melonds,
    Melondsds,
    Mgba,
    #[serde(rename = "mupen64plus_next")]
    Mupen64plusNext,
    #[serde(rename = "parallel_n64")]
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
            AppSettingsService::get_config_dir()
                .expect("Config path must be available")
                .display()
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
                    RetroarchCore::Lrps2 => "pcsx2_libretro.so",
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
                    RetroarchCore::Lrps2 => "pcsx2_libretro.so",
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
                    RetroarchCore::Lrps2 => "pcsx2_libretro.dll",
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
                    RetroarchCore::Lrps2 => "pcsx2_libretro.dylib",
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
            RetroarchRunner::NativeMacOs => PathBuf::from("/usr/bin/open"),
            RetroarchRunner::NativeLinux => PathBuf::from("retroarch"),
        }
    }

    fn runner_name(&self) -> &'static str {
        match &self.runner {
            RetroarchRunner::FlatpakLinux => "Flatpak/RetroArch",
            RetroarchRunner::NativeLinux => "RetroArch (Linux)",
            RetroarchRunner::NativeWindows => "RetroArch (Windows)",
            RetroarchRunner::NativeMacOs => "RetroArch (macOS)",
        }
    }

    fn check_core_installed(&self) -> Result<(), Error> {
        require_core_installed(self.core_path().is_file(), &self.core)
    }

    fn core_path(&self) -> PathBuf {
        self.core_directory().join(self.core_filename)
    }

    fn record_launch_diagnostic(&self, diagnostic: &str) -> String {
        let log_path = Path::new(&self.rommate_config_path).with_file_name("retroarch-launch.log");
        match OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .and_then(|mut log| log.write_all(diagnostic.as_bytes()))
        {
            Ok(()) => format!("Details logged to {}.", log_path.display()),
            Err(error) => format!("Could not write launch log: {error}"),
        }
    }

    async fn create_config_file(&self) -> Result<(), Error> {
        // Create directories path if it does not exist
        create_dir_all(AppSettingsService::get_config_dir()?)?;

        let mut file = File::create(&self.rommate_config_path)?;

        let platform_path = &self.rom_platform_path;
        let save_download_path = AppSettingsService::get_rom_save_dir(platform_path)?;
        let state_download_path = AppSettingsService::get_rom_state_dir(platform_path)?;

        file.write_all(
            format!(
                "
                savefile_directory = \"{}\"
                savestate_directory = \"{}\"
                sort_savefiles_enable = \"false\"
                sort_savestates_enable = \"false\"
                savestate_thumbnail_enable = \"true\"
                savestate_auto_save = \"true\"
                autosave_interval = \"0\"
                video_screenshot_show_message = \"false\"
            ",
                save_download_path.display(),
                state_download_path.display()
            )
            .as_bytes(),
        )?;

        Ok(())
    }

    pub async fn play(&self, app_handle: &AppHandle) -> Result<(), Error> {
        self.check_core_installed()?;
        let executable = self.emulator_executable();
        self.create_config_file().await?;

        create_dir_all(AppSettingsService::get_rom_save_dir(
            &self.rom_platform_path,
        )?)?;
        create_dir_all(AppSettingsService::get_rom_state_dir(
            &self.rom_platform_path,
        )?)?;

        let download_dir = AppSettingsService::get_roms_dir()?;
        let shell = app_handle.shell();
        let executable = executable.to_string_lossy().to_string();
        let core_path = self.core_path();
        let core_path = core_path.to_string_lossy().to_string();
        let command = match self.runner {
            RetroarchRunner::FlatpakLinux => shell
                .command(&executable)
                .env_clear()
                .envs(std::env::vars_os().filter(|(key, _)| key != "LD_LIBRARY_PATH"))
                .args([
                    "run",
                    "org.libretro.RetroArch",
                    "--fullscreen",
                    "--appendconfig",
                    &self.rommate_config_path,
                    "-L",
                    &core_path,
                    format!("{}{path}", download_dir.display(), path = self.rom_path).as_str(),
                ]),
            RetroarchRunner::NativeWindows => shell.command(&executable).args([
                "--fullscreen",
                "--appendconfig",
                &self.rommate_config_path,
                "-L",
                &core_path,
                format!(
                    "{}{}",
                    download_dir.display(),
                    self.rom_path.replace("/", "\\")
                )
                .as_str(),
            ]),
            RetroarchRunner::NativeMacOs => shell.command(&executable).args(macos_open_args(vec![
                "--fullscreen".to_string(),
                "--appendconfig".to_string(),
                self.rommate_config_path.clone(),
                "-L".to_string(),
                core_path.clone(),
                format!("{}{}", download_dir.display(), self.rom_path),
            ])),
            RetroarchRunner::NativeLinux => shell.command(&executable).args([
                "--fullscreen",
                "--appendconfig",
                &self.rommate_config_path,
                "-L",
                &core_path,
                format!("{}{}", download_dir.display(), self.rom_path).as_str(),
            ]),
        };

        let output = match command.output().await {
            Ok(output) => output,
            Err(error) => {
                let diagnostic = format!(
                    "Could not execute {} at {}: {error}\n",
                    self.runner_name(),
                    executable
                );
                eprintln!("[RetroArch launch failure]\n{diagnostic}");
                let log_note = self.record_launch_diagnostic(&diagnostic);
                return Err(Error::InternalServer(format!("{log_note} {diagnostic}")));
            }
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let details = if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            };
            let diagnostic = format!(
                "{} exited with {}.\n\
                 stdout:\n{}\n\
                 stderr:\n{}\n",
                self.runner_name(),
                exit_status_description(output.status.code()),
                stdout.trim(),
                stderr.trim()
            );
            eprintln!("[RetroArch launch failure]\n{diagnostic}");
            let log_note = self.record_launch_diagnostic(&diagnostic);
            return Err(Error::InternalServer(format!(
                "{log_note} {} output: {}",
                self.runner_name(),
                if details.is_empty() {
                    "no diagnostic output was produced"
                } else {
                    details
                }
            )));
        }

        Ok(())
    }
}

fn macos_open_args(retroarch_args: Vec<String>) -> Vec<String> {
    let mut args = vec![
        "-W".to_string(),
        "-n".to_string(),
        "-a".to_string(),
        "RetroArch".to_string(),
        "--args".to_string(),
    ];
    args.extend(retroarch_args);
    args
}

fn exit_status_description(code: Option<i32>) -> String {
    if let Some(code) = code {
        return format!("exit code {code}");
    }

    "termination without an exit code (possibly a signal)".to_string()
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

    use super::{
        exit_status_description, macos_open_args, require_core_installed, resolve_core_directory,
        RetroarchCore, RetroarchRunner, RetroarchService,
    };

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

    #[test]
    fn launches_macos_retroarch_through_launch_services() {
        let args = macos_open_args(vec![
            "--fullscreen".to_string(),
            "--appendconfig".to_string(),
            "/Users/test/rommate-config.cfg".to_string(),
            "-L".to_string(),
            "/Users/test/cores/mgba_libretro.dylib".to_string(),
            "/Users/test/ROMs/game.gba".to_string(),
        ]);

        assert_eq!(
            args,
            vec![
                "-W".to_string(),
                "-n".to_string(),
                "-a".to_string(),
                "RetroArch".to_string(),
                "--args".to_string(),
                "--fullscreen".to_string(),
                "--appendconfig".to_string(),
                "/Users/test/rommate-config.cfg".to_string(),
                "-L".to_string(),
                "/Users/test/cores/mgba_libretro.dylib".to_string(),
                "/Users/test/ROMs/game.gba".to_string(),
            ]
        );
    }

    #[test]
    fn describes_termination_without_an_exit_code() {
        assert_eq!(
            exit_status_description(None),
            "termination without an exit code (possibly a signal)"
        );
        assert_eq!(exit_status_description(Some(1)), "exit code 1");
    }

    #[test]
    fn serializes_and_deserializes_canonical_libretro_core_ids() {
        let cores = [
            ("bsnes_hd_beta", RetroarchCore::BsnesHdBeta),
            ("genesis_plus_gx", RetroarchCore::GenesisPlusGx),
            ("genesis_plus_gx_wide", RetroarchCore::GenesisPlusGxWide),
            ("pcsx_rearmed", RetroarchCore::Pcsx),
            ("lrps2", RetroarchCore::Lrps2),
            ("mupen64plus_next", RetroarchCore::Mupen64plusNext),
            ("parallel_n64", RetroarchCore::ParallelN64),
        ];

        for (id, core) in cores {
            assert_eq!(
                serde_json::from_str::<RetroarchCore>(&format!("\"{id}\"")).unwrap(),
                core
            );
            assert_eq!(serde_json::to_string(&core).unwrap(), format!("\"{id}\""));
        }
    }

    #[test]
    fn uses_the_lrps2_core_library_filename_for_each_platform() {
        let platforms = [
            (RetroarchRunner::NativeLinux, "pcsx2_libretro.so"),
            (RetroarchRunner::NativeWindows, "pcsx2_libretro.dll"),
            (RetroarchRunner::NativeMacOs, "pcsx2_libretro.dylib"),
            (RetroarchRunner::FlatpakLinux, "pcsx2_libretro.so"),
        ];

        for (runner, expected_filename) in platforms {
            let service = RetroarchService::new(
                runner,
                RetroarchCore::Lrps2,
                String::new(),
                1,
                String::new(),
            );
            assert_eq!(service.core_filename, expected_filename);
        }
    }
}
