use async_trait::async_trait;

use crate::{enums::error::Error, models::rom::Rom};

use super::{
    common::invalid_save_file,
    platforms::{GameCubeSaveBackend, SrmSaveBackend, WiiSaveBackend},
    types::LocalSaveFile,
};

pub(super) enum SaveWriteTarget<'a> {
    Srm,
    GameCube { file_name: &'a str },
    Wii,
}

pub(super) enum SaveDeleteTarget<'a> {
    Srm,
    GameCube { file_name: Option<&'a str> },
    Wii,
}

#[async_trait]
pub(super) trait SaveBackend: Send + Sync {
    async fn read_local_save_file(&self, rom: &Rom) -> Result<LocalSaveFile, Error>;

    async fn write_local_save_file(
        &self,
        rom: &Rom,
        target: SaveWriteTarget<'_>,
        bytes: &[u8],
    ) -> Result<(), Error>;

    async fn delete_local_save_file(
        &self,
        rom: &Rom,
        target: SaveDeleteTarget<'_>,
    ) -> Result<(), Error>;
}

enum BackendKind {
    Srm,
    GameCube,
    Wii,
}

fn backend_kind_for_platform(platform_slug: &str) -> BackendKind {
    match platform_slug.to_ascii_lowercase().as_str() {
        "gc" | "ngc" => BackendKind::GameCube,
        "wii" => BackendKind::Wii,
        _ => BackendKind::Srm,
    }
}

pub(super) fn write_target_for_platform<'a>(
    platform_slug: &str,
    file_name: Option<&'a str>,
) -> Result<SaveWriteTarget<'a>, Error> {
    match backend_kind_for_platform(platform_slug) {
        BackendKind::Srm => Ok(SaveWriteTarget::Srm),
        BackendKind::GameCube => Ok(SaveWriteTarget::GameCube {
            file_name: file_name
                .ok_or_else(|| invalid_save_file("A GameCube save filename is required."))?,
        }),
        BackendKind::Wii => Ok(SaveWriteTarget::Wii),
    }
}

pub(super) fn delete_target_for_platform<'a>(
    platform_slug: &str,
    file_name: Option<&'a str>,
) -> SaveDeleteTarget<'a> {
    match backend_kind_for_platform(platform_slug) {
        BackendKind::Srm => SaveDeleteTarget::Srm,
        BackendKind::GameCube => SaveDeleteTarget::GameCube { file_name },
        BackendKind::Wii => SaveDeleteTarget::Wii,
    }
}

pub(super) fn for_rom(rom: &Rom) -> Box<dyn SaveBackend> {
    match backend_kind_for_platform(&rom.platform_slug) {
        BackendKind::Srm => Box::new(SrmSaveBackend),
        BackendKind::GameCube => Box::new(GameCubeSaveBackend),
        BackendKind::Wii => Box::new(WiiSaveBackend),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        backend_kind_for_platform, delete_target_for_platform, write_target_for_platform,
        BackendKind, SaveDeleteTarget, SaveWriteTarget,
    };

    #[test]
    fn selects_platform_backends_for_supported_slugs() {
        assert!(matches!(
            backend_kind_for_platform("gc"),
            BackendKind::GameCube
        ));
        assert!(matches!(
            backend_kind_for_platform("NGC"),
            BackendKind::GameCube
        ));
        assert!(matches!(backend_kind_for_platform("Wii"), BackendKind::Wii));
    }

    #[test]
    fn selects_srm_backend_by_default() {
        assert!(matches!(
            backend_kind_for_platform("snes"),
            BackendKind::Srm
        ));
        assert!(matches!(
            backend_kind_for_platform("unknown-platform"),
            BackendKind::Srm
        ));
    }

    #[test]
    fn creates_write_targets_for_the_selected_backend() {
        assert!(matches!(
            write_target_for_platform("snes", None).unwrap(),
            SaveWriteTarget::Srm
        ));
        assert!(matches!(
            write_target_for_platform("gc", Some("01-GZ2E.gci")).unwrap(),
            SaveWriteTarget::GameCube {
                file_name: "01-GZ2E.gci"
            }
        ));
        assert!(matches!(
            write_target_for_platform("wii", None).unwrap(),
            SaveWriteTarget::Wii
        ));
        assert!(write_target_for_platform("ngc", None).is_err());
    }

    #[test]
    fn creates_delete_targets_for_the_selected_backend() {
        assert!(matches!(
            delete_target_for_platform("snes", None),
            SaveDeleteTarget::Srm
        ));
        assert!(matches!(
            delete_target_for_platform("ngc", None),
            SaveDeleteTarget::GameCube { file_name: None }
        ));
        assert!(matches!(
            delete_target_for_platform("wii", None),
            SaveDeleteTarget::Wii
        ));
    }
}
