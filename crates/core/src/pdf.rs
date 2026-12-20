use std::{error::Error, fmt, fs, io, path::Path};

use printpdf::{Op, PdfDocument, PdfPage, PdfSaveOptions, Pt, RawImage, XObjectTransform};

use crate::Folder;

const DPI: f32 = 300.;
const POINTS_PER_INCH: f32 = 72.;

/// The reason a PDF export failed.
#[derive(Debug)]
pub enum ExportError {
    /// A page file could not be read, or the PDF could not be written.
    Io(io::Error),
    /// A page file is not a PNG image that can be decoded.
    Image {
        /// The file name of the page.
        file_name: String,
        /// The message of the decoder.
        message: String,
    },
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Image { file_name, message } => write!(f, "{file_name}: {message}"),
        }
    }
}

impl Error for ExportError {}

impl From<io::Error> for ExportError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Writes the pages of a folder to a PDF, one image per page, in page order.
///
/// Each PDF page has the size of its image at 300 dpi.
///
/// # Errors
///
/// Returns an error when a page file cannot be read or decoded, or the PDF cannot be written.
pub fn export_pdf(folder: &Folder, out: &Path) -> Result<(), ExportError> {
    let mut document = PdfDocument::new("sss-fold");
    let mut pages = Vec::new();
    for page in folder.pages() {
        let bytes = fs::read(folder.dir().join(page.file_name()))?;
        let image = RawImage::decode_from_bytes(&bytes, &mut Vec::new()).map_err(|message| {
            ExportError::Image {
                file_name: page.file_name().to_string(),
                message,
            }
        })?;
        let width = Pt(image.width as f32 * POINTS_PER_INCH / DPI);
        let height = Pt(image.height as f32 * POINTS_PER_INCH / DPI);
        let id = document.add_image(&image);
        let transform = XObjectTransform {
            dpi: Some(DPI),
            ..Default::default()
        };
        pages.push(PdfPage::new(
            width.into(),
            height.into(),
            vec![Op::UseXobject { id, transform }],
        ));
    }
    let bytes = document
        .with_pages(pages)
        .save(&PdfSaveOptions::default(), &mut Vec::new());
    fs::write(out, bytes)?;
    Ok(())
}
