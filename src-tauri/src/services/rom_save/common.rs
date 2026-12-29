use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use crate::enums::error::Error;

pub(super) fn persist_bytes(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let mut temporary = tempfile::NamedTempFile::new_in(
        path.parent()
            .ok_or_else(|| invalid_save_file("Invalid save path."))?,
    )?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(path)
        .map_err(|error| Error::Io(error.error))?;
    Ok(())
}

pub(super) fn remove_save_file(path: PathBuf) -> Result<(), Error> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn invalid_save_file(message: &str) -> Error {
    Error::InternalServer(message.to_string())
}
