use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    sync::Mutex,
    time::UNIX_EPOCH,
};

use tokio_util::sync::CancellationToken;

use crate::{enums::error::Error, models::downloaded_rom::DownloadedRom};

use super::downloader::DownloaderService;

#[derive(Default)]
pub struct InstalledRomScanService {
    scan_lock: tokio::sync::Mutex<()>,
    state: Mutex<ScanState>,
}

#[derive(Default)]
struct ScanState {
    ongoing_scan_request: Option<Arc<ScanRequest>>,
}

struct ScanRequest {
    id: String,
    cancellation_token: CancellationToken,
}

impl InstalledRomScanService {
    pub async fn scan(&self, scan_id: String) -> Result<Option<Vec<DownloadedRom>>, Error> {
        let download_directory = PathBuf::from(DownloaderService::get_roms_download_path()?);
        let request = Arc::new(ScanRequest {
            id: scan_id,
            cancellation_token: CancellationToken::new(),
        });
        self.set_ongoing_request(Arc::clone(&request));
        let _scan_lock = self.scan_lock.lock().await;

        if request.cancellation_token.is_cancelled() {
            self.finish_request(&request);
            return Ok(None);
        }

        let cancellation_token = request.cancellation_token.clone();
        let task_result = tauri::async_runtime::spawn_blocking(move || {
            scan_download_directory(&download_directory, &cancellation_token)
        })
        .await;

        self.finish_request(&request);
        task_result.map_err(|error| Error::InternalServer(error.to_string()))?
    }

    pub fn cancel(&self, scan_id: &str) {
        if let Some(request) = self.state.lock().unwrap().ongoing_scan_request.as_ref() {
            if request.id == scan_id {
                request.cancellation_token.cancel();
            }
        }
    }

    fn set_ongoing_request(&self, request: Arc<ScanRequest>) {
        let mut state = self.state.lock().unwrap();
        if let Some(previous_request) = state.ongoing_scan_request.as_ref() {
            previous_request.cancellation_token.cancel();
        }
        state.ongoing_scan_request = Some(request);
    }

    fn finish_request(&self, request: &Arc<ScanRequest>) {
        let mut state = self.state.lock().unwrap();
        if state
            .ongoing_scan_request
            .as_ref()
            .is_some_and(|latest| Arc::ptr_eq(latest, request))
        {
            state.ongoing_scan_request = None;
        }
    }
}

fn scan_download_directory(
    download_directory: &Path,
    cancellation_token: &CancellationToken,
) -> Result<Option<Vec<DownloadedRom>>, Error> {
    if cancellation_token.is_cancelled() {
        return Ok(None);
    }

    let platforms = match fs::read_dir(download_directory) {
        Ok(platforms) => platforms,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Some(Vec::new()));
        }
        Err(error) => return Err(error.into()),
    };
    let mut roms = Vec::new();

    for platform in platforms {
        if cancellation_token.is_cancelled() {
            return Ok(None);
        }
        let platform = platform?;
        let Some(platform_roms) = scan_platform(&platform, cancellation_token)? else {
            return Ok(None);
        };
        roms.extend(platform_roms);
    }

    Ok(Some(roms))
}

fn scan_platform(
    platform: &fs::DirEntry,
    cancellation_token: &CancellationToken,
) -> Result<Option<Vec<DownloadedRom>>, Error> {
    if !platform.file_type()?.is_dir() {
        return Ok(Some(Vec::new()));
    }
    let Some(platform_slug) = platform.file_name().into_string().ok() else {
        return Ok(Some(Vec::new()));
    };

    let mut roms = Vec::new();
    for entry in fs::read_dir(platform.path())? {
        if cancellation_token.is_cancelled() {
            return Ok(None);
        }
        if let Some(rom) = scan_entry(entry?, &platform_slug)? {
            roms.push(rom);
        }
    }

    Ok(Some(roms))
}

fn scan_entry(entry: fs::DirEntry, platform_slug: &str) -> Result<Option<DownloadedRom>, Error> {
    let file_type = entry.file_type()?;
    if !file_type.is_file() && !file_type.is_dir() {
        return Ok(None);
    }
    let Some(file_name) = entry.file_name().into_string().ok() else {
        return Ok(None);
    };
    if file_name.ends_with(".rommate-partial") {
        return Ok(None);
    }

    let metadata = entry.metadata()?;
    let installed_at_ms = metadata
        .created()
        .ok()
        .into_iter()
        .chain(metadata.modified().ok())
        .filter_map(|time| time.duration_since(UNIX_EPOCH).ok())
        .filter_map(|duration| u64::try_from(duration.as_millis()).ok())
        .max();

    Ok(Some(DownloadedRom {
        platform_slug: platform_slug.to_string(),
        file_name,
        is_directory: file_type.is_dir(),
        installed_at_ms,
    }))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;
    use tokio_util::sync::CancellationToken;

    use super::scan_download_directory;

    #[test]
    fn lists_files_and_directories_one_level_below_each_platform() {
        let temp = tempdir().unwrap();
        let platform = temp.path().join("snes");
        fs::create_dir(&platform).unwrap();
        fs::write(platform.join("game.sfc"), b"rom").unwrap();
        fs::write(platform.join("game.sfc.rommate-partial"), b"partial").unwrap();
        fs::create_dir(platform.join("multi-disc")).unwrap();
        fs::write(platform.join("multi-disc/disc-1.bin"), b"rom").unwrap();
        fs::write(temp.path().join("not-a-platform.txt"), b"ignore").unwrap();

        let roms = scan_download_directory(temp.path(), &CancellationToken::new())
            .unwrap()
            .unwrap();

        assert_eq!(roms.len(), 2);
        let file = roms.iter().find(|rom| rom.file_name == "game.sfc").unwrap();
        assert_eq!(file.platform_slug, "snes");
        assert!(!file.is_directory);
        assert!(file.installed_at_ms.is_some());
        let directory = roms
            .iter()
            .find(|rom| rom.file_name == "multi-disc")
            .unwrap();
        assert!(directory.is_directory);
    }

    #[test]
    fn missing_download_directory_is_an_empty_inventory() {
        let temp = tempdir().unwrap();

        let roms = scan_download_directory(&temp.path().join("missing"), &CancellationToken::new())
            .unwrap()
            .unwrap();

        assert!(roms.is_empty());
    }

    #[test]
    fn canceled_scan_does_not_return_a_partial_inventory() {
        let temp = tempdir().unwrap();
        let cancellation_token = CancellationToken::new();
        cancellation_token.cancel();

        assert!(scan_download_directory(temp.path(), &cancellation_token)
            .unwrap()
            .is_none());
    }
}
