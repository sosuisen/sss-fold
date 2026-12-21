use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    Folder, Page,
    export::{ExportError, ZineRenderer, page_image},
};

/// Writes the pages into `out_dir` as image files, numbered from `001-` in page order.
///
/// It calls [`export_numbered_page`] for every page.
///
/// # Errors
///
/// Returns an error when a page file cannot be read or drawn, or a file cannot be written.
pub fn export_numbered(
    folder: &Folder,
    out_dir: &Path,
    render_zine: ZineRenderer,
) -> Result<(), ExportError> {
    for (index, page) in folder.pages().iter().enumerate() {
        export_numbered_page(folder, out_dir, index, page, render_zine)?;
    }
    Ok(())
}

/// Writes one page into `out_dir` as an image file with a number before its name.
///
/// `index` is the place of the page in the page order, counted from 0. The number is one more,
/// so the first page gets `001-`. An image page is copied as it is. A `.zine` page is drawn by
/// `render_zine` and saved as PNG.
///
/// # Errors
///
/// Returns an error when the page file cannot be read or drawn, or the file cannot be written.
pub fn export_numbered_page(
    folder: &Folder,
    out_dir: &Path,
    index: usize,
    page: &Page,
    render_zine: ZineRenderer,
) -> Result<(), ExportError> {
    let name = if page.is_zine() {
        Path::new(page.file_name()).with_extension("png")
    } else {
        PathBuf::from(page.file_name())
    };
    let numbered = format!("{:03}-{}", index + 1, name.display());
    fs::write(
        out_dir.join(numbered),
        page_image(folder, page, render_zine)?,
    )?;
    Ok(())
}
