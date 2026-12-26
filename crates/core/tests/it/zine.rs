use std::{
    cell::RefCell,
    fs::{self, File},
    io::{Cursor, Write},
    path::Path,
};

use lopdf::{Dictionary, Document, Object, Stream, dictionary};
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

const ZINE_TITLE: &[u8] = b"title of the zine page";

#[derive(Clone, Copy, PartialEq)]
enum Holder {
    Page,
    Parent,
    Both,
}

fn content(text: &str) -> Vec<u8> {
    format!("BT /F1 12 Tf 10 10 Td ({text}) Tj ET").into_bytes()
}

fn page_attributes(document: &mut Document, width: f32, height: f32) -> Dictionary {
    let font = document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    dictionary! {
        "MediaBox" => vec![0.into(), 0.into(), width.into(), height.into()],
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
    }
}

fn one_page_pdf(width: f32, height: f32, text: &str, holder: Holder) -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let content_id = document.add_object(Stream::new(Dictionary::new(), content(text)));
    let mut page = dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => content_id,
    };
    let mut pages = dictionary! { "Type" => "Pages", "Count" => 1 };
    if holder != Holder::Parent {
        page.extend(&page_attributes(&mut document, width, height));
    }
    if holder == Holder::Both {
        pages.extend(&dictionary! {
            "MediaBox" => vec![0.into(), 0.into(), 9.into(), 9.into()],
            "Resources" => Dictionary::new(),
        });
    }
    if holder == Holder::Parent {
        pages.extend(&page_attributes(&mut document, width, height));
    }
    let page_id = document.add_object(page);
    pages.set("Kids", vec![Object::Reference(page_id)]);
    document.objects.insert(pages_id, pages.into());
    saved(document, pages_id)
}

fn pdf_without_pages() -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let pages_id = document.add_object(dictionary! {
        "Type" => "Pages",
        "Count" => 0,
        "Kids" => Vec::<Object>::new(),
    });
    saved(document, pages_id)
}

fn saved(mut document: Document, pages_id: lopdf::ObjectId) -> Vec<u8> {
    let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    let info = document.add_object(dictionary! {
        "Title" => Object::string_literal(ZINE_TITLE),
    });
    document.trailer.set("Root", catalog);
    document.trailer.set("Info", info);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    bytes
}

fn two_page_pdf() -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let kids: Vec<Object> = (0..2)
        .map(|_| {
            let mut page = dictionary! { "Type" => "Page", "Parent" => pages_id };
            page.extend(&page_attributes(&mut document, 200., 100.));
            Object::Reference(document.add_object(page))
        })
        .collect();
    let pages = dictionary! { "Type" => "Pages", "Count" => 2, "Kids" => kids };
    document.objects.insert(pages_id, pages.into());
    saved(document, pages_id)
}

fn pdf_with_a_kid_that_is_no_page() -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let kid = document.add_object(Object::Integer(7));
    let pages_id = document.add_object(dictionary! {
        "Type" => "Pages",
        "Count" => 1,
        "Kids" => vec![Object::Reference(kid)],
    });
    saved(document, pages_id)
}

fn pdf_without_its_font() -> Vec<u8> {
    let bytes = one_page_pdf(300., 100., "second", Holder::Page);
    let mut document = Document::load_mem(&bytes).unwrap();
    let page = pages_of(&document)[0];
    let font = font_reference(&document, page).unwrap();
    let content = document.get_page_contents(page)[0];
    let lost = Object::Reference(font);
    let page = document.get_dictionary_mut(page).unwrap();
    page.set("Annots", vec![lost.clone()]);
    let stream = document.objects.get_mut(&content).unwrap();
    stream.as_stream_mut().unwrap().dict.set("Marker", lost);
    document.objects.remove(&font).unwrap();
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    bytes
}

fn font_reference(document: &Document, page: lopdf::ObjectId) -> lopdf::Result<lopdf::ObjectId> {
    document
        .get_dictionary(page)?
        .get(b"Resources")?
        .as_dict()?
        .get(b"Font")?
        .as_dict()?
        .get(b"F1")?
        .as_reference()
}

fn nested_pdf() -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let root_id = document.new_object_id();
    let middle_id = document.new_object_id();
    let page = document.add_object(dictionary! { "Type" => "Page", "Parent" => middle_id });
    let mut middle = dictionary! {
        "Type" => "Pages",
        "Parent" => root_id,
        "Count" => 1,
        "Kids" => vec![Object::Reference(page)],
    };
    middle.extend(&page_attributes(&mut document, 200., 100.));
    document.objects.insert(middle_id, middle.into());
    let root = dictionary! {
        "Type" => "Pages",
        "Count" => 1,
        "Kids" => vec![Object::Reference(middle_id)],
        "CropBox" => vec![10.into(), 10.into(), 150.into(), 80.into()],
        "Rotate" => 90,
    };
    document.objects.insert(root_id, root.into());
    saved(document, root_id)
}

fn count_of_type(document: &Document, name: &[u8]) -> usize {
    document
        .objects
        .values()
        .filter_map(|object| object.as_dict().ok())
        .filter(|dict| dict.get_type().is_ok_and(|found| found == name))
        .count()
}

fn contains(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

fn pages_of(document: &Document) -> Vec<lopdf::ObjectId> {
    document.page_iter().collect()
}

fn page_sizes(document: &Document) -> Vec<(f32, f32)> {
    pages_of(document)
        .into_iter()
        .map(|page| {
            let media_box = document
                .get_dictionary(page)
                .unwrap()
                .get(b"MediaBox")
                .unwrap()
                .as_array()
                .unwrap();
            let side = |index: usize| media_box[index].as_float().unwrap().round();
            (side(2) - side(0), side(3) - side(1))
        })
        .collect()
}

fn image_counts(document: &Document) -> Vec<usize> {
    pages_of(document)
        .into_iter()
        .map(|page| document.get_page_images(page).unwrap().len())
        .collect()
}

fn font_names(document: &Document, page: lopdf::ObjectId) -> Vec<String> {
    let direct = document.get_dictionary(page).unwrap().has(b"Resources");
    assert!(direct, "the page must hold its own resources");
    document
        .get_page_fonts(page)
        .unwrap()
        .into_keys()
        .map(|name| String::from_utf8(name).unwrap())
        .collect()
}

fn content_of(document: &Document, page: lopdf::ObjectId) -> Vec<u8> {
    let joined = document.get_page_content(page);
    joined.strip_suffix(b"\n").unwrap_or(&joined).to_vec()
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

// PDFへ書き出すと、.zineのページは、レンダラーが作ったPDFのページのまま入る。ページの大きさ、フォント、中身は変わらず、ページは画像にならない。画像のページは、今までどおり、1画像のページである。順序は、ページ順である。
#[test]
fn exporting_a_pdf_puts_a_zine_page_in_as_the_pdf_page_of_the_renderer() {
    let dir = TempDir::new().unwrap();
    image::RgbImage::new(300, 600)
        .save(dir.path().join("sample-a.png"))
        .unwrap();
    write_zine(dir.path(), "sample-b.zine", None);
    image::RgbImage::new(600, 300)
        .save(dir.path().join("sample-c.png"))
        .unwrap();
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let asked = RefCell::new(Vec::new());

    export_pdf(&folder, &pdf, &|path| {
        asked.borrow_mut().push(path.to_path_buf());
        Ok(one_page_pdf(200., 100., "sample text", Holder::Page))
    })
    .unwrap();

    let document = Document::load(&pdf).unwrap();
    let pages = pages_of(&document);
    assert_eq!(
        page_sizes(&document),
        [(72., 144.), (200., 100.), (144., 72.)]
    );
    assert_eq!(image_counts(&document), [1, 0, 1]);
    assert_eq!(font_names(&document, pages[1]), ["F1"]);
    assert_eq!(content_of(&document, pages[1]), content("sample text"));
    assert_eq!(asked.into_inner(), [dir.path().join("sample-b.zine")]);
}

// .zineのページが2つあっても、それぞれのページが自分の中身とフォントを持つ。
#[test]
fn exporting_a_pdf_keeps_the_contents_of_each_zine_page_apart() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample-a.zine", None);
    write_zine(dir.path(), "sample-b.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &|path| {
        let (width, text) = if path.ends_with("sample-a.zine") {
            (200., "first")
        } else {
            (300., "second")
        };
        Ok(one_page_pdf(width, 100., text, Holder::Page))
    })
    .unwrap();

    let document = Document::load(&pdf).unwrap();
    let pages = pages_of(&document);
    assert_eq!(page_sizes(&document), [(200., 100.), (300., 100.)]);
    assert_eq!(content_of(&document, pages[0]), content("first"));
    assert_eq!(content_of(&document, pages[1]), content("second"));
    for page in pages {
        assert_eq!(font_names(&document, page), ["F1"]);
    }
}

// .zineのページの大きさとリソースが、PDFのページの親に書かれていても、書き出したPDFのページは、その大きさとフォントを持つ。ページ自身に書かれた値は、親の値より優先される。
#[test]
fn exporting_a_pdf_keeps_the_size_and_fonts_that_a_zine_page_takes_from_its_parent() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample-a.zine", None);
    write_zine(dir.path(), "sample-b.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &|path| {
        let holder = if path.ends_with("sample-a.zine") {
            Holder::Parent
        } else {
            Holder::Both
        };
        Ok(one_page_pdf(200., 100., "sample text", holder))
    })
    .unwrap();

    let document = Document::load(&pdf).unwrap();
    let pages = pages_of(&document);
    assert_eq!(page_sizes(&document), [(200., 100.), (200., 100.)]);
    for page in pages {
        assert_eq!(font_names(&document, page), ["F1"]);
    }
}

// .zineのページのPDFに、行き先のない参照が、ディクショナリー、配列、ストリームのディクショナリーの中にあっても、書き出したPDFで、その参照は、ほかのページのオブジェクトを指さず、nullになる。
#[test]
fn exporting_a_pdf_does_not_point_a_dangling_reference_of_a_zine_page_at_another_page() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample-a.zine", None);
    write_zine(dir.path(), "sample-b.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &|path| {
        Ok(if path.ends_with("sample-a.zine") {
            one_page_pdf(200., 100., "first", Holder::Page)
        } else {
            pdf_without_its_font()
        })
    })
    .unwrap();

    let document = Document::load(&pdf).unwrap();
    let pages = pages_of(&document);
    assert_eq!(font_names(&document, pages[0]), ["F1"]);
    assert_eq!(font_names(&document, pages[1]), [] as [&str; 0]);
    assert_eq!(content_of(&document, pages[1]), content("second"));
    let page = document.get_dictionary(pages[1]).unwrap();
    assert_eq!(
        page.get(b"Annots").unwrap().as_array().unwrap(),
        &[Object::Null]
    );
    let stream = document.get_page_contents(pages[1])[0];
    let stream = document.get_object(stream).unwrap().as_stream().unwrap();
    assert_eq!(stream.dict.get(b"Marker").unwrap(), &Object::Null);
}

// 書き出したPDFには、カタログとページツリーのノードが1つずつあり、ノードのCountはページの数である。
#[test]
fn exporting_a_pdf_gives_one_catalog_and_one_page_tree_node_that_counts_the_pages() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_zine(dir.path(), "sample-b.zine", None);
    write_zine(dir.path(), "sample-c.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &|_| Ok(nested_pdf())).unwrap();

    let document = Document::load(&pdf).unwrap();
    assert_eq!(count_of_type(&document, b"Catalog"), 1);
    assert_eq!(count_of_type(&document, b"Pages"), 1);
    assert_eq!(count_of_type(&document, b"Page"), 3);
    let root = document.catalog().unwrap().get(b"Pages").unwrap();
    let tree = document
        .get_dictionary(root.as_reference().unwrap())
        .unwrap();
    assert_eq!(tree.get(b"Count").unwrap().as_i64().unwrap(), 3);
    assert_eq!(tree.get(b"Kids").unwrap().as_array().unwrap().len(), 3);
}

// .zineのページのPDFが2段のページツリーを持ち、大きさとリソースが近い親に、CropBoxとRotateが遠い親に書かれていても、書き出したPDFのページは、その4つを持つ。
#[test]
fn exporting_a_pdf_keeps_what_a_zine_page_takes_from_two_levels_of_parents() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    export_pdf(&folder, &pdf, &|_| Ok(nested_pdf())).unwrap();

    let document = Document::load(&pdf).unwrap();
    let pages = pages_of(&document);
    assert_eq!(page_sizes(&document), [(200., 100.)]);
    assert_eq!(font_names(&document, pages[0]), ["F1"]);
    let page = document.get_dictionary(pages[0]).unwrap();
    let crop_box: Vec<f32> = page
        .get(b"CropBox")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|side| side.as_float().unwrap())
        .collect();
    assert_eq!(crop_box, [10., 10., 150., 80.]);
    assert_eq!(page.get(b"Rotate").unwrap().as_i64().unwrap(), 90);
}

// 書き出したPDFには、.zineのページのPDFが持っていたタイトルは入らない。
#[test]
fn exporting_a_pdf_drops_the_title_of_the_pdf_of_a_zine_page() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let page = one_page_pdf(200., 100., "sample text", Holder::Page);
    assert!(contains(&page, ZINE_TITLE));

    export_pdf(&folder, &pdf, &|_| Ok(page.clone())).unwrap();

    assert!(!contains(&fs::read(&pdf).unwrap(), ZINE_TITLE));
}

// レンダラーが返したものがPDFとして読めないとき、ページがちょうど1つでないPDFのとき（ページがない、ページとして読めない、2ページある）は、書き出しは.zineのエラーになり、ファイル名が入る。
#[test]
fn exporting_a_pdf_fails_with_a_zine_error_when_the_renderer_does_not_give_one_pdf_page() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");

    for bytes in [
        png_bytes(4, 4),
        pdf_without_pages(),
        pdf_with_a_kid_that_is_no_page(),
        two_page_pdf(),
    ] {
        let error = export_pdf(&folder, &pdf, &|_| Ok(bytes.clone())).unwrap_err();

        assert!(matches!(error, ExportError::Zine { .. }), "{error:?}");
        assert!(error.to_string().starts_with("sample.zine: "), "{error}");
        assert!(!pdf.exists());
    }
}

// PDFへ書き出すときも、レンダラーが.zineを描けないと、書き出しは.zineのエラーになる。
#[test]
fn exporting_a_pdf_fails_with_a_zine_error_when_the_renderer_fails() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine", None);
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();

    let error = export_pdf(&folder, &out.path().join("pages.pdf"), &|_| {
        Err("cannot draw".to_string())
    })
    .unwrap_err();

    assert_eq!(error.to_string(), "sample.zine: cannot draw");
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
