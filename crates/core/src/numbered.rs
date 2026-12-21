use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    Folder,
    export::{ExportError, ZineRenderer, page_image},
};

/// Writes the pages into `out_dir` as image files, numbered from `001-` in page order.
///
/// An image page is copied as it is. A `.zine` page is drawn by `render_zine` and saved as PNG.
///
/// # Errors
///
/// Returns an error when a page file cannot be read or drawn, or a file cannot be written.
pub fn export_numbered(
    folder: &Folder,
    out_dir: &Path,
    render_zine: ZineRenderer,
) -> Result<(), ExportError> {
    for (number, page) in (1..).zip(folder.pages()) {
        let name = if page.is_zine() {
            Path::new(page.file_name()).with_extension("png")
        } else {
            PathBuf::from(page.file_name())
        };
        let numbered = format!("{number:03}-{}", name.display());
        fs::write(
            out_dir.join(numbered),
            page_image(folder, page, render_zine)?,
        )?;
    }
    Ok(())
}
