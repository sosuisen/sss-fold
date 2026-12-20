use std::{fs, path::Path};

use crate::{
    Folder,
    export::{ExportError, ZineRenderer, page_png},
};

/// Writes the pages into `out_dir` as PNG files, numbered from `000-` in page order.
///
/// A PNG page is copied as it is. A `.zine` page is drawn by `render_zine`.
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
        let stem = Path::new(page.file_name()).with_extension("png");
        let numbered = format!("{index:03}-{}", stem.display());
        fs::write(out_dir.join(numbered), page_png(folder, page, render_zine)?)?;
    }
    Ok(())
}
