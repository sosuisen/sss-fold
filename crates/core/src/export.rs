use std::{error::Error, fmt, fs, io, path::Path};

use crate::{Folder, Page};

/// A function that draws the `.zine` file at a path and returns the bytes of the result.
///
/// The PDF export takes a function that returns a PDF with exactly one page. The numbered
/// export takes one that returns a PNG.
pub type ZineRenderer<'a> = &'a dyn Fn(&Path) -> Result<Vec<u8>, String>;

/// The reason an export failed.
#[derive(Debug)]
pub enum ExportError {
    /// A page file could not be read, or the output could not be written.
    Io(io::Error),
    /// A page file is not an image that can be decoded.
    Image {
        /// The file name of the page.
        file_name: String,
        /// The message of the decoder.
        message: String,
    },
    /// A `.zine` page could not be drawn, or what the renderer returned for the PDF export is
    /// not a PDF with exactly one page.
    Zine {
        /// The file name of the page.
        file_name: String,
        /// The message of the renderer, or of the code that reads the PDF.
        message: String,
    },
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Image { file_name, message } | Self::Zine { file_name, message } => {
                write!(f, "{file_name}: {message}")
            }
        }
    }
}

impl Error for ExportError {}

impl From<io::Error> for ExportError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub(crate) fn page_image(
    folder: &Folder,
    page: &Page,
    render_zine: ZineRenderer,
) -> Result<Vec<u8>, ExportError> {
    let path = folder.dir().join(page.file_name());
    if page.is_zine() {
        render_zine(&path).map_err(|message| ExportError::Zine {
            file_name: page.file_name().to_string(),
            message,
        })
    } else {
        Ok(fs::read(path)?)
    }
}
