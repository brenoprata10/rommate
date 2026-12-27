use futures_util::StreamExt;
use reqwest::Response;
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{ipc::Channel, State};
use tokio::{
    fs::{self, File},
    io::AsyncWriteExt,
    sync::watch,
};
use tokio_util::sync::CancellationToken;

use crate::{
    enums::{download_event::DownloadEvent, error::Error},
    AppState,
};

pub struct DownloaderService {}

pub struct DownloadControl {
    pub cancellation_token: CancellationToken,
    pub finished: watch::Receiver<bool>,
}

const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);
const PARTIAL_SUFFIX: &str = ".rommate-partial";

impl DownloaderService {
    pub async fn with_stream(
        id: String,
        response: Response,
        file_path: String,
        content_length: u64,
        on_event: Channel<DownloadEvent>,
        cancellation_token: CancellationToken,
    ) -> Result<(), Error> {
        let temporary_path = format!("{file_path}{PARTIAL_SUFFIX}");
        let result = Self::write_stream(
            id.clone(),
            response,
            temporary_path.clone(),
            content_length,
            on_event.clone(),
            cancellation_token,
        )
        .await;

        match result {
            Ok(()) => {
                match fs::remove_file(&file_path).await {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
                match fs::rename(&temporary_path, &file_path).await {
                    Ok(()) => Ok(()),
                    Err(error) => {
                        let _ = fs::remove_file(&temporary_path).await;
                        Err(error.into())
                    }
                }
            }
            Err(error) => {
                let _ = fs::remove_file(&temporary_path).await;
                Err(error)
            }
        }
    }

    async fn write_stream(
        id: String,
        response: Response,
        file_path: String,
        content_length: u64,
        on_event: Channel<DownloadEvent>,
        cancellation_token: CancellationToken,
    ) -> Result<(), Error> {
        let mut stream = response.bytes_stream();
        let mut downloaded: usize = 0;

        let start_time = Instant::now();
        let mut last_reported_mb: usize = 0;
        let mut last_reported_at = start_time;
        let mut has_reported_progress = false;
        let mb_size = 1024usize * 1024;

        let mut file = File::create(&file_path).await?;

        if cancellation_token.is_cancelled() {
            return Err(Error::DownloadCancelled(id));
        }

        let _ = on_event.send(DownloadEvent::Started { id: id.clone() });

        while let Some(chunk) = stream.next().await {
            if cancellation_token.is_cancelled() {
                return Err(Error::DownloadCancelled(id));
            }
            let chunk = chunk?;
            file.write_all(&chunk).await?;

            downloaded += chunk.len();

            let current_mb = downloaded / mb_size;
            if !has_reported_progress
                || current_mb > last_reported_mb
                || last_reported_at.elapsed() >= PROGRESS_INTERVAL
            {
                last_reported_mb = current_mb;
                last_reported_at = Instant::now();
                has_reported_progress = true;

                let speed = DownloaderService::get_speed(downloaded as f64, start_time);
                let progress =
                    DownloaderService::get_progress(downloaded as f64, content_length as f64);

                let _ = on_event.send(DownloadEvent::Progress {
                    id: id.clone(),
                    downloaded: downloaded as f64,
                    progress,
                    speed,
                });
            }
        }

        file.flush().await?;
        Ok(())
    }

    pub fn get_speed(downloaded: f64, elapsed_instant: Instant) -> f64 {
        let elapsed = elapsed_instant.elapsed().as_secs_f64();
        if elapsed > 0.0 {
            downloaded / elapsed / 1024.0 / 1024.0 // MB/s
        } else {
            0.0
        }
    }

    pub fn get_progress(downloaded: f64, content_length: f64) -> u32 {
        if content_length > 0.0 {
            (downloaded / content_length * 100.0).clamp(0.0, 100.0) as u32
        } else {
            0
        }
    }

    pub fn get_download_path() -> Result<String, Error> {
        let home_dir_path = match dirs::home_dir() {
            Some(path) => Ok(path),
            None => Err(Error::InternalServer(
                "Could not retrieve home folder.".to_string(),
            )),
        }?;

        Ok(format!(
            "{}/Rommate",
            home_dir_path
                .to_str()
                .expect("Failed to parse home dir to string.")
        ))
    }

    pub fn get_config_path() -> Result<String, Error> {
        let download_path = Self::get_download_path()?;

        Ok(format!("{}/config", download_path))
    }

    pub fn get_saves_download_path() -> Result<String, Error> {
        let download_path = Self::get_download_path()?;

        Ok(format!("{}/saves", download_path))
    }

    pub fn get_rom_save_dir(platform_fs_slug: &str) -> Result<String, Error> {
        Ok(format!(
            "{}/{}",
            DownloaderService::get_saves_download_path()?,
            platform_fs_slug,
        ))
    }

    pub fn get_state_download_path() -> Result<String, Error> {
        let download_path = Self::get_download_path()?;

        Ok(format!("{}/states", download_path))
    }

    pub fn get_rom_state_dir(platform_fs_slug: &str) -> Result<String, Error> {
        Ok(format!(
            "{}/{}",
            DownloaderService::get_state_download_path()?,
            platform_fs_slug,
        ))
    }

    pub fn get_roms_download_path() -> Result<String, Error> {
        let download_path = Self::get_download_path()?;

        Ok(format!("{}/roms", download_path))
    }

    pub async fn cancel_download(
        state: State<'_, Mutex<AppState>>,
        id: String,
    ) -> Result<(), Error> {
        let mut finished = {
            let state = state.lock().unwrap();
            let Some(download) = state.downloads.get(&id) else {
                return Ok(());
            };
            download.cancellation_token.cancel();
            download.finished.clone()
        };

        while !*finished.borrow_and_update() {
            if finished.changed().await.is_err() {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::DownloaderService;

    #[test]
    fn progress_is_bounded_by_zero_and_one_hundred() {
        assert_eq!(DownloaderService::get_progress(50.0, 100.0), 50);
        assert_eq!(DownloaderService::get_progress(120.0, 100.0), 100);
        assert_eq!(DownloaderService::get_progress(50.0, 0.0), 0);
    }
}
