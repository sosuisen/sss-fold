use std::{fs, io::Cursor, path::Path};

use image::{DynamicImage, ImageDecoder, ImageError, ImageReader, metadata::Orientation};
use printpdf::{
    Op, PdfDocument, PdfPage, PdfSaveOptions, Pt, RawImage, RawImageData, RawImageFormat,
    XObjectTransform,
};

use crate::{
    Folder, Page,
    export::{ExportError, ZineRenderer, page_image},
};

const DPI: f32 = 300.;
const POINTS_PER_INCH: f32 = 72.;

/// A PDF that takes its pages one at a time, so that the caller can show the progress.
pub struct PdfExport {
    document: PdfDocument,
    pages: Vec<PdfPage>,
}

impl Default for PdfExport {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfExport {
    /// Creates a PDF with no pages.
    pub fn new() -> Self {
        Self {
            document: PdfDocument::new(""),
            pages: Vec::new(),
        }
    }

    /// Adds a page of the folder as the next page of the PDF.
    ///
    /// The PDF page has the size of the image at 300 dpi. The image keeps every pixel. It is
    /// turned and flipped as the orientation in its EXIF data says. A `.zine` page is drawn by
    /// `render_zine`.
    ///
    /// # Errors
    ///
    /// Returns an error when the page file cannot be read, drawn or decoded.
    pub fn add_page(
        &mut self,
        folder: &Folder,
        page: &Page,
        render_zine: ZineRenderer,
    ) -> Result<(), ExportError> {
        let bytes = page_image(folder, page, render_zine)?;
        let image = upright_image(&bytes).map_err(|message| ExportError::Image {
            file_name: page.file_name().to_string(),
            message,
        })?;
        let width = Pt(image.width as f32 * POINTS_PER_INCH / DPI);
        let height = Pt(image.height as f32 * POINTS_PER_INCH / DPI);
        let id = self.document.add_image(&image);
        let transform = XObjectTransform {
            dpi: Some(DPI),
            ..Default::default()
        };
        self.pages.push(PdfPage::new(
            width.into(),
            height.into(),
            vec![Op::UseXobject { id, transform }],
        ));
        Ok(())
    }

    /// Writes the PDF to `out`.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn save(mut self, out: &Path) -> Result<(), ExportError> {
        let options = PdfSaveOptions {
            image_optimization: None,
            ..Default::default()
        };
        let bytes = self
            .document
            .with_pages(self.pages)
            .save(&options, &mut Vec::new());
        fs::write(out, bytes)?;
        Ok(())
    }
}

/// Writes the pages of a folder to a PDF, one image per page, in page order.
///
/// It adds every page to a [`PdfExport`] and saves it.
///
/// # Errors
///
/// Returns an error when a page file cannot be read, drawn or decoded, or the PDF cannot be
/// written.
pub fn export_pdf(
    folder: &Folder,
    out: &Path,
    render_zine: ZineRenderer,
) -> Result<(), ExportError> {
    let mut pdf = PdfExport::new();
    for page in folder.pages() {
        pdf.add_page(folder, page, render_zine)?;
    }
    pdf.save(out)
}

fn upright_image(bytes: &[u8]) -> Result<RawImage, String> {
    let orientation = exif_orientation(bytes).map_err(|error| error.to_string())?;
    if orientation == Orientation::NoTransforms {
        return RawImage::decode_from_bytes(bytes, &mut Vec::new());
    }
    let mut image = image::load_from_memory(bytes).map_err(|error| error.to_string())?;
    image.apply_orientation(orientation);
    raw_image(image)
}

fn raw_image(image: DynamicImage) -> Result<RawImage, String> {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let (data_format, pixels) = match image {
        DynamicImage::ImageLuma16(buffer) => (RawImageFormat::R16, buffer.into_raw()),
        DynamicImage::ImageLumaA16(buffer) => (RawImageFormat::RG16, buffer.into_raw()),
        DynamicImage::ImageRgb16(buffer) => (RawImageFormat::RGB16, buffer.into_raw()),
        DynamicImage::ImageRgba16(buffer) => (RawImageFormat::RGBA16, buffer.into_raw()),
        other => return RawImage::from_dynamic_image(other),
    };
    Ok(RawImage {
        pixels: RawImageData::U16(pixels),
        width,
        height,
        data_format,
        tag: Vec::new(),
    })
}

fn exif_orientation(bytes: &[u8]) -> Result<Orientation, ImageError> {
    ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?
        .orientation()
}
