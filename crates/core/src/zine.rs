use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

use zip::{ZipArchive, result::ZipError};

const THUMBNAIL_NAME: &str = "thumbnail.jpg";

/// Returns the JPEG bytes of the thumbnail inside a `.zine` file, or `None` when it has none.
///
/// # Errors
///
/// Returns an error when the file cannot be read as a zip archive.
pub fn zine_thumbnail(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut zip = ZipArchive::new(File::open(path)?)?;
    let mut entry = match zip.by_name(THUMBNAIL_NAME) {
        Ok(entry) => entry,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}
