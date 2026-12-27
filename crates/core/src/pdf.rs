use std::{collections::BTreeSet, fs, io, io::Cursor, path::Path};

use image::{DynamicImage, ImageDecoder, ImageError, ImageReader, metadata::Orientation};
use lopdf::{Dictionary, Document, Object, ObjectId, dictionary};
use printpdf::{
    Op, PdfDocument, PdfPage, PdfSaveOptions, Pt, RawImage, RawImageData, RawImageFormat,
    XObjectTransform,
};

use crate::{
    Folder, Page,
    export::{ExportError, ZineRenderer},
};

const DPI: f32 = 300.;
const POINTS_PER_INCH: f32 = 72.;

const PDF_VERSION: &str = "1.7";
const INHERITED: [&[u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

/// A PDF that takes its pages one at a time, so that the caller can show the progress.
pub struct PdfExport {
    document: Document,
    pages: Vec<ObjectId>,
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
            document: Document::with_version(PDF_VERSION),
            pages: Vec::new(),
        }
    }

    /// Adds a page of the folder as the next page of the PDF.
    ///
    /// An image page becomes a PDF page with the size of the image at 300 dpi. The image keeps
    /// every pixel. It is turned and flipped as the orientation in its EXIF data says.
    ///
    /// For a `.zine` page, `render_zine` must return a PDF with exactly one page. The page goes
    /// into this PDF as it is, with its size, fonts and contents. The title and the dates of
    /// that PDF are left out.
    ///
    /// # Errors
    ///
    /// Returns an error when the page file cannot be read or decoded, when `render_zine` fails,
    /// or when what it returns is not a PDF with exactly one page.
    pub fn add_page(
        &mut self,
        folder: &Folder,
        page: &Page,
        render_zine: ZineRenderer,
    ) -> Result<(), ExportError> {
        let file_name = || page.file_name().to_string();
        let path = folder.dir().join(page.file_name());
        if page.is_zine() {
            let zine_error = |message| ExportError::Zine {
                file_name: file_name(),
                message,
            };
            let bytes = render_zine(&path).map_err(zine_error)?;
            return self.add_pdf(&bytes).map_err(zine_error);
        }
        let image_error = |message| ExportError::Image {
            file_name: file_name(),
            message,
        };
        let image = upright_image(&fs::read(path)?).map_err(image_error)?;
        self.add_pdf(&image_page(&image)).map_err(image_error)
    }

    fn add_pdf(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut document = Document::load_mem(bytes).map_err(|error| error.to_string())?;
        let ids: BTreeSet<ObjectId> = document.objects.keys().copied().collect();
        for object in document.objects.values_mut() {
            clear_dangling_references(object, &ids);
        }
        document.renumber_objects_with(self.document.max_id + 1);
        let pages: Vec<ObjectId> = document.page_iter().collect();
        let [id] = pages[..] else {
            let count = pages.len();
            return Err(format!("the PDF must have 1 page, but it has {count}"));
        };
        let page = document
            .get_dictionary(id)
            .map_err(|error| format!("the page of the PDF cannot be read: {error}"))?;
        let inherited = inherited_attributes(&document, page);
        if let Ok(page) = document.get_dictionary_mut(id) {
            for (key, value) in inherited {
                page.set(key, value);
            }
        }
        self.document.max_id = document.max_id;
        self.document.objects.extend(document.objects);
        self.pages.push(id);
        Ok(())
    }

    /// Writes the PDF to `out`.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn save(mut self, out: &Path) -> Result<(), ExportError> {
        let pages_id = self.document.new_object_id();
        for page in &self.pages {
            if let Ok(page) = self.document.get_dictionary_mut(*page) {
                page.set("Parent", pages_id);
            }
        }
        let kids: Vec<Object> = self.pages.iter().copied().map(Object::Reference).collect();
        let pages = dictionary! {
            "Type" => "Pages",
            "Count" => kids.len() as i64,
            "Kids" => kids,
        };
        self.document.objects.insert(pages_id, pages.into());
        let catalog = self.document.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        self.document.trailer.set("Root", catalog);
        self.document.prune_objects();
        let mut bytes = Vec::new();
        self.document
            .save_to(&mut bytes)
            .map_err(io::Error::other)?;
        fs::write(out, bytes)?;
        Ok(())
    }
}

fn clear_dangling_references(object: &mut Object, ids: &BTreeSet<ObjectId>) {
    match object {
        Object::Reference(id) if !ids.contains(id) => *object = Object::Null,
        Object::Array(items) => {
            for item in items {
                clear_dangling_references(item, ids);
            }
        }
        Object::Dictionary(dictionary) => clear_in_dictionary(dictionary, ids),
        Object::Stream(stream) => clear_in_dictionary(&mut stream.dict, ids),
        _ => {}
    }
}

fn clear_in_dictionary(dictionary: &mut Dictionary, ids: &BTreeSet<ObjectId>) {
    for (_, value) in dictionary.iter_mut() {
        clear_dangling_references(value, ids);
    }
}

fn inherited_attributes(document: &Document, page: &Dictionary) -> Vec<(&'static [u8], Object)> {
    let mut found = Vec::new();
    for key in INHERITED {
        let mut node = page;
        while !node.has(key) {
            let parent = node.get(b"Parent").and_then(Object::as_reference);
            match parent.and_then(|id| document.get_dictionary(id)) {
                Ok(parent) => node = parent,
                Err(_) => break,
            }
        }
        if let Ok(value) = node.get(key) {
            found.push((key, value.clone()));
        }
    }
    found
}

fn image_page(image: &RawImage) -> Vec<u8> {
    let width = Pt(image.width as f32 * POINTS_PER_INCH / DPI);
    let height = Pt(image.height as f32 * POINTS_PER_INCH / DPI);
    let mut document = PdfDocument::new("");
    let id = document.add_image(image);
    let transform = XObjectTransform {
        dpi: Some(DPI),
        ..Default::default()
    };
    let page = PdfPage::new(
        width.into(),
        height.into(),
        vec![Op::UseXobject { id, transform }],
    );
    let options = PdfSaveOptions {
        image_optimization: None,
        ..Default::default()
    };
    document
        .with_pages(vec![page])
        .save(&options, &mut Vec::new())
}

/// Writes the pages of a folder to a PDF, in page order.
///
/// It adds every page to a [`PdfExport`] and saves it. `render_zine` must return a PDF with
/// exactly one page for a `.zine` page, as [`PdfExport::add_page`] says.
///
/// # Errors
///
/// Returns the errors of [`PdfExport::add_page`] and [`PdfExport::save`].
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
