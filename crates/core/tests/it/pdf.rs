use std::{fs, path::Path};

use printpdf::{PdfDocument, PdfParseOptions, RawImageData, XObject};
use sss_fold_core::{ExportError, Folder, export_pdf};
use tempfile::TempDir;

fn no_zine(_: &Path) -> Result<Vec<u8>, String> {
    unreachable!("the folder has no zine page")
}

fn write_png(dir: &Path, name: &str, width: u32, height: u32) {
    image::RgbImage::new(width, height)
        .save(dir.join(name))
        .unwrap();
}

fn page_sizes_in_points(pdf: &Path) -> Vec<(f32, f32)> {
    let bytes = fs::read(pdf).unwrap();
    let document =
        PdfDocument::parse(&bytes, &PdfParseOptions::default(), &mut Vec::new()).unwrap();
    document
        .pages
        .iter()
        .map(|page| {
            (
                page.media_box.width.0.round(),
                page.media_box.height.0.round(),
            )
        })
        .collect()
}

// ページ順のPDFが書き出される。1ページは1画像で、大きさは画像の300dpiでの寸法である。
#[test]
fn exporting_writes_one_pdf_page_per_image_in_page_order() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png", 300, 600);
    write_png(dir.path(), "sample-b.png", 600, 300);
    let mut folder = Folder::open(dir.path()).unwrap();
    let wide = folder.pages()[1].id();
    folder.move_page(wide, 0).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &no_zine).unwrap();

    assert_eq!(page_sizes_in_points(&pdf), [(144., 72.), (72., 144.)]);
}

// PNGとして読めないページがあると、書き出しは画像のエラーになる。
#[test]
fn exporting_a_page_that_is_not_a_png_image_fails_with_an_image_error() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("sample-broken.png"), "not an image").unwrap();
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();

    let result = export_pdf(&folder, &out.path().join("pages.pdf"), &no_zine);

    assert!(matches!(result, Err(ExportError::Image { .. })));
}

// 大きな画像も、ピクセルを減らさず、色を変えずにPDFへ入る。
#[test]
fn exporting_keeps_every_pixel_of_a_large_image() {
    let dir = TempDir::new().unwrap();
    let picture = image::RgbImage::from_fn(1200, 1000, |x, y| {
        image::Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8])
    });
    picture.save(dir.path().join("sample-large.png")).unwrap();
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &no_zine).unwrap();

    let bytes = fs::read(&pdf).unwrap();
    let document =
        PdfDocument::parse(&bytes, &PdfParseOptions::default(), &mut Vec::new()).unwrap();
    let images: Vec<_> = document
        .resources
        .xobjects
        .map
        .values()
        .filter_map(|xobject| match xobject {
            XObject::Image(image) => Some(image),
            _ => None,
        })
        .collect();
    assert_eq!(images.len(), 1);
    assert_eq!((images[0].width, images[0].height), (1200, 1000));
    assert_eq!(images[0].pixels, RawImageData::U8(picture.into_raw()));
}

// JPEG、BMP、GIF、WebPのページも、画像の300dpiでの寸法のページとしてPDFに入る。
#[test]
fn exporting_writes_jpeg_bmp_gif_and_webp_pages_at_their_sizes() {
    let dir = TempDir::new().unwrap();
    image::RgbImage::new(600, 300)
        .save(dir.path().join("sample-a.jpg"))
        .unwrap();
    for name in ["sample-b.bmp", "sample-c.gif", "sample-d.webp"] {
        image::RgbaImage::new(300, 600)
            .save(dir.path().join(name))
            .unwrap();
    }
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &no_zine).unwrap();

    assert_eq!(
        page_sizes_in_points(&pdf),
        [(144., 72.), (72., 144.), (72., 144.), (72., 144.)]
    );
}

// PDFのタイトルのプロパティは、空である。
#[test]
fn exporting_leaves_the_title_of_the_pdf_empty() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample.png", 2, 3);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &no_zine).unwrap();

    let bytes = fs::read(&pdf).unwrap();
    let document =
        PdfDocument::parse(&bytes, &PdfParseOptions::default(), &mut Vec::new()).unwrap();
    assert_eq!(document.metadata.info.document_title, "");
    assert!(!bytes.windows(8).any(|window| window == b"sss-fold"));
}
