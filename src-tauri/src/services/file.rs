use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::{env, fs::exists, path::PathBuf, process::Command};

use crate::enums::error::Error;

use super::downloader::DownloaderService;

pub struct FileService {}

impl FileService {
    pub async fn is_downloaded(file_name: String, platform_slug: String) -> Result<bool, Error> {
        let download_directory = DownloaderService::get_roms_download_path()?;
        let is_downloaded = exists(format!("{download_directory}/{platform_slug}/{file_name}"))?;

        Ok(is_downloaded)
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
                Command::new("xdg-open").arg(path).spawn()?;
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
