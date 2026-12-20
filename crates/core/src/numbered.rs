use std::{fs, io, path::Path};

use crate::Folder;

/// Copies the page images into `out_dir`, with number prefixes from `000-` in page order.
///
/// # Errors
///
/// Returns an error when a page file cannot be copied.
pub fn export_numbered(folder: &Folder, out_dir: &Path) -> io::Result<()> {
    for (index, page) in folder.pages().iter().enumerate() {
        let numbered = format!("{index:03}-{}", page.file_name());
        fs::copy(folder.dir().join(page.file_name()), out_dir.join(numbered))?;
    }
    Ok(())
}
