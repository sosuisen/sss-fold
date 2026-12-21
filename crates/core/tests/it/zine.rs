use std::{
    fs::{self, File},
    io::{Cursor, Write},
    path::Path,
};

use printpdf::{PdfDocument, PdfParseOptions};
use sss_fold_core::{ExportError, Folder, export_numbered, export_pdf, zine_thumbnail};
use tempfile::TempDir;
use zip::{ZipWriter, write::SimpleFileOptions};

const THUMBNAIL: &[u8] = b"jpeg bytes of the thumbnail";

fn write_png(dir: &Path, name: &str) {
    image::RgbImage::new(2, 3).save(dir.join(name)).unwrap();
}

fn write_zine(dir: &Path, name: &str, thumbnail: Option<&[u8]>) {
    let mut zip = ZipWriter::new(File::create(dir.join(name)).unwrap());
    zip.start_file("manifest.json", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"{}").unwrap();
    if let Some(bytes) = thumbnail {
        zip.start_file("thumbnail.jpg", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::RgbImage::new(width, height)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn page_names(folder: &Folder) -> Vec<&str> {
    folder.pages().iter().map(|page| page.file_name()).collect()
}

fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

// フォルダーの.zineは、PNGと同じくページになり、辞書順に並ぶ。
#[test]
fn opening_a_folder_lists_zine_files_as_pages_among_the_png_files() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_zine(dir.path(), "sample-b.zine", None);
    write_png(dir.path(), "sample-c.png");

    let folder = Folder::open(dir.path()).unwrap();

    assert_eq!(
        page_names(&folder),
        ["sample-a.png", "sample-b.zine", "sample-c.png"]
    );
}

// 外部の.zineを取り込むと、フォルダーへコピーされ、その位置のページになる。
#[test]
fn importing_an_outside_zine_copies_it_into_the_gap() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let outside = TempDir::new().unwrap();
    write_zine(outside.path(), "sample-z.zine", None);
    let mut folder = Folder::open(dir.path()).unwrap();

    folder
        .import(&[outside.path().join("sample-z.zine")], 0)
        .unwrap();

    assert_eq!(page_names(&folder), ["sample-z.zine", "sample-a.png"]);
    assert!(dir.path().join("sample-z.zine").exists());
}

// .zineの中のthumbnail.jpgが、サムネイルとして取り出される。
#[test]
fn the_thumbnail_of_a_zine_is_the_thumbnail_jpg_inside_it() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", Some(THUMBNAIL));

    let thumbnail = zine_thumbnail(&dir.path().join("sample.zine")).unwrap();

    assert_eq!(thumbnail.as_deref(), Some(THUMBNAIL));
}

// thumbnail.jpgのない.zineでは、サムネイルは「ない」になる。
#[test]
fn a_zine_without_thumbnail_jpg_has_no_thumbnail() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);

    let thumbnail = zine_thumbnail(&dir.path().join("sample.zine")).unwrap();

    assert_eq!(thumbnail, None);
}

// 連番で書き出すと、.zineのページは、レンダラーが描いたPNGとして書き出される。
#[test]
fn exporting_numbered_writes_a_zine_page_as_the_png_drawn_by_the_renderer() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_zine(dir.path(), "sample-b.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let drawn = png_bytes(4, 4);

    export_numbered(&folder, out.path(), &|_| Ok(drawn.clone())).unwrap();

    assert_eq!(
        file_names(out.path()),
        ["001-sample-a.png", "002-sample-b.png"]
    );
    assert_eq!(
        fs::read(out.path().join("002-sample-b.png")).unwrap(),
        drawn
    );
}

// PDFへ書き出すと、.zineのページは、レンダラーが描いたPNGの大きさのページになる。
#[test]
fn exporting_a_pdf_draws_a_zine_page_from_the_png_of_the_renderer() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &|_| Ok(png_bytes(600, 300))).unwrap();

    let bytes = fs::read(&pdf).unwrap();
    let document =
        PdfDocument::parse(&bytes, &PdfParseOptions::default(), &mut Vec::new()).unwrap();
    let media_box = &document.pages[0].media_box;
    assert_eq!(
        (media_box.width.0.round(), media_box.height.0.round()),
        (144., 72.)
    );
}

// レンダラーが.zineを描けないと、書き出しは.zineのエラーになる。
#[test]
fn exporting_fails_with_a_zine_error_when_the_renderer_fails() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();

    let result = export_numbered(&folder, out.path(), &|_| Err("cannot draw".to_string()));

    assert!(matches!(result, Err(ExportError::Zine { .. })));
}

// .zineのエラーの文には、ファイル名とレンダラーの理由が入る。
#[test]
fn a_zine_error_names_the_file_and_the_reason_of_the_renderer() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();

    let error =
        export_numbered(&folder, out.path(), &|_| Err("cannot draw".to_string())).unwrap_err();

    assert_eq!(error.to_string(), "sample.zine: cannot draw");
}
