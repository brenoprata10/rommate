use std::path::Path;

const GST_PLUGIN_PATH_VARS: [&str; 2] = ["GST_PLUGIN_SYSTEM_PATH_1_0", "GST_PLUGIN_SYSTEM_PATH"];

fn without_stale_appdir_paths(value: &str, appdir: &Path) -> Option<String> {
    let paths: Vec<&str> = value
        .split(':')
        .filter(|entry| !entry.is_empty())
        .filter(|entry| {
            let path = Path::new(entry);
            !path.starts_with(appdir) || path.is_dir()
        })
        .collect();

    if paths.is_empty() {
        None
    } else {
        Some(paths.join(":"))
    }
}

pub fn clear_apprun_gstreamer_paths() {
    let Some(appdir) = std::env::var_os("APPDIR") else {
        return;
    };
    if appdir.is_empty() {
        return;
    }

    let appdir = std::path::PathBuf::from(appdir);
    for name in GST_PLUGIN_PATH_VARS {
        let Ok(value) = std::env::var(name) else {
            continue;
        };
        match without_stale_appdir_paths(&value, &appdir) {
            Some(cleaned) => std::env::set_var(name, cleaned),
            None => std::env::remove_var(name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::without_stale_appdir_paths;
    use std::path::Path;

    #[test]
    fn removes_missing_plugin_paths_inside_the_appimage() {
        let appdir = Path::new("/tmp/.mount_rommate");
        assert_eq!(
            without_stale_appdir_paths(
                "/tmp/.mount_rommate/usr/lib/gstreamer-1.0:/tmp/.mount_rommate/usr/lib/gstreamer",
                appdir,
            ),
            None
        );
    }

    #[test]
    fn preserves_host_paths_and_real_plugin_directories() {
        let appdir = tempfile::tempdir().unwrap();
        let real_plugin_dir = appdir.path().join("usr/lib/gstreamer-1.0");
        std::fs::create_dir_all(&real_plugin_dir).unwrap();
        let value = format!("/usr/lib/gstreamer-1.0:{}", real_plugin_dir.display(),);

        assert_eq!(
            without_stale_appdir_paths(&value, appdir.path()),
            Some(value)
        );
    }

    #[test]
    fn preserves_non_appimage_entries_when_removing_stale_entries() {
        let appdir = Path::new("/tmp/.mount_rommate");

        assert_eq!(
            without_stale_appdir_paths(
                "/usr/lib/gstreamer-1.0:/tmp/.mount_rommate/usr/lib/gstreamer-1.0",
                appdir,
            ),
            Some("/usr/lib/gstreamer-1.0".to_string())
        );
    }
}
