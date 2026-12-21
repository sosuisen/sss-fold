use std::{fs, path::Path};

use printpdf::{Op, PdfDocument, PdfPage, PdfSaveOptions, Pt, RawImage, XObjectTransform};

use crate::{
    Folder,
    export::{ExportError, ZineRenderer, page_image},
};

const DPI: f32 = 300.;
const POINTS_PER_INCH: f32 = 72.;

/// Writes the pages of a folder to a PDF, one image per page, in page order.
///
/// Each PDF page has the size of its image at 300 dpi. The images keep every pixel. A `.zine` page is drawn by `render_zine`.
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
    let mut document = PdfDocument::new("sss-fold");
    let mut pages = Vec::new();
    for page in folder.pages() {
        let bytes = page_image(folder, page, render_zine)?;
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
    let options = PdfSaveOptions {
        image_optimization: None,
        ..Default::default()
    };
    let bytes = document.with_pages(pages).save(&options, &mut Vec::new());
    fs::write(out, bytes)?;
    Ok(())
}
