//! Headless tests of the app window.

use std::{
    cell::{Cell, RefCell},
    fs::{self, File},
    io::{Cursor, Write},
    path::{Path, PathBuf},
    rc::Rc,
};

use std::{num::NonZeroU32, time::Duration};

use freya_testing::prelude::*;
use lopdf::{Document, Object, dictionary};
use sss_fold::{AppExit, Browser, Dialogs, Drawn, FileOpener, ZineDrawer};
use sss_fold_core::Folder;
use sss_zine_document::{Frame, ObjectId, RgbColor, Sheet, SheetSize, TextObject, WritingMode};
use tempfile::TempDir;
use zip::{ZipWriter, write::SimpleFileOptions};

const FIRST_ROW_Y: f64 = 178.;
const OPEN_BUTTON: (f64, f64) = (60., 53.);
const EXPORT_BUTTON: (f64, f64) = (180., 53.);
const NUMBERED_EXPORT_BUTTON: (f64, f64) = (300., 53.);

fn write_png(dir: &Path, name: &str) {
    image::RgbImage::new(2, 3).save(dir.join(name)).unwrap();
}

fn write_zine(dir: &Path, name: &str) {
    let mut thumbnail = Cursor::new(Vec::new());
    image::RgbImage::new(4, 6)
        .write_to(&mut thumbnail, image::ImageFormat::Jpeg)
        .unwrap();
    let mut zip = ZipWriter::new(File::create(dir.join(name)).unwrap());
    zip.start_file("thumbnail.jpg", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(thumbnail.get_ref()).unwrap();
    zip.finish().unwrap();
}

fn page_names(dir: &Path) -> Vec<String> {
    let folder = Folder::open(dir).unwrap();
    folder
        .pages()
        .iter()
        .map(|page| page.file_name().to_string())
        .collect()
}

fn drop_files(runner: &mut TestingRunner, x: f64, y: f64, file_paths: Vec<PathBuf>) {
    runner.send_event(PlatformEvent::File {
        name: FileEventName::FileDrop,
        cursor: (x, y).into(),
        file_paths,
    });
    runner.sync_and_update();
}

fn answering(
    folder: Option<PathBuf>,
    pdf: Option<PathBuf>,
    numbered_dir: Option<PathBuf>,
) -> Dialogs {
    Dialogs::new(
        move || {
            let folder = folder.clone();
            async move { folder }
        },
        move || {
            let pdf = pdf.clone();
            async move { pdf }
        },
        move || {
            let numbered_dir = numbered_dir.clone();
            async move { numbered_dir }
        },
    )
}

const DRAWN_ZINE: &[u8] = b"png bytes drawn from a zine";

fn zine_pdf() -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let page = document.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 200.into(), 100.into()],
    });
    let pages = dictionary! {
        "Type" => "Pages",
        "Count" => 1,
        "Kids" => vec![Object::Reference(page)],
    };
    document.objects.insert(pages_id, pages.into());
    let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    document.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).unwrap();
    bytes
}

fn fake_drawer() -> ZineDrawer {
    ZineDrawer::new(
        |_| Ok(DRAWN_ZINE.to_vec().into()),
        |_| Ok(zine_pdf().into()),
    )
}

fn page_sizes(pdf: &Path) -> Vec<(f32, f32)> {
    let document = Document::load(pdf).unwrap();
    document
        .page_iter()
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

fn launch_with(initial_dir: Option<PathBuf>, dialogs: Dialogs) -> TestingRunner {
    let drawer = fake_drawer();
    launch_drawing_with(initial_dir, dialogs, drawer)
}

fn launch_drawing_with(
    initial_dir: Option<PathBuf>,
    dialogs: Dialogs,
    drawer: ZineDrawer,
) -> TestingRunner {
    launch_exiting_with(initial_dir, dialogs, drawer, AppExit::new(|| {}))
}

fn launch_exiting_with(
    initial_dir: Option<PathBuf>,
    dialogs: Dialogs,
    drawer: ZineDrawer,
    exit: AppExit,
) -> TestingRunner {
    launch_with_os(
        initial_dir,
        dialogs,
        drawer,
        exit,
        Browser::new(|_| {}),
        FileOpener::new(|_| {}),
    )
}

fn launch_with_os(
    initial_dir: Option<PathBuf>,
    dialogs: Dialogs,
    drawer: ZineDrawer,
    exit: AppExit,
    browser: Browser,
    opener: FileOpener,
) -> TestingRunner {
    let (mut runner, ()) = TestingRunner::new(
        move || {
            sss_fold::app(
                initial_dir.clone(),
                dialogs.clone(),
                drawer.clone(),
                exit.clone(),
                browser.clone(),
                opener.clone(),
            )
        },
        (800., 600.).into(),
        |_| {},
        1.,
    );
    runner.sync_and_update();
    runner
}

fn launch(dir: &Path) -> TestingRunner {
    launch_with(Some(dir.to_path_buf()), answering(None, None, None))
}

fn click_and_settle(runner: &mut TestingRunner, x: f64, y: f64) {
    runner.click_cursor((x, y));
    runner.poll(Duration::from_millis(10), Duration::from_millis(100));
}

// 「フォルダーを開く」ボタンで選んだフォルダーが開かれ、ページの順序が保存される。
#[test]
fn the_open_button_opens_the_chosen_folder_and_saves_the_page_order() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let dialogs = answering(Some(dir.path().to_path_buf()), None, None);
    let mut runner = launch_with(None, dialogs);

    click_and_settle(&mut runner, OPEN_BUTTON.0, OPEN_BUTTON.1);

    assert!(dir.path().join("sss-fold.json").exists());
}

// 「エクスポート」ボタンで選んだ保存先に、PDFが書き出される。
#[test]
fn the_export_button_writes_a_pdf_to_the_chosen_file() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let dialogs = answering(None, Some(pdf.clone()), None);
    let mut runner = launch_with(Some(dir.path().to_path_buf()), dialogs);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(fs::read(&pdf).unwrap().starts_with(b"%PDF"));
}

// 「連番でエクスポート」ボタンで選んだフォルダーに、001-からの番号を付けた画像が書き出される。
#[test]
fn the_numbered_export_button_writes_numbered_images_to_the_chosen_folder() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, None, Some(out.path().to_path_buf()));
    let mut runner = launch_with(Some(dir.path().to_path_buf()), dialogs);

    click_and_settle(
        &mut runner,
        NUMBERED_EXPORT_BUTTON.0,
        NUMBERED_EXPORT_BUTTON.1,
    );

    assert!(out.path().join("001-sample-a.png").exists());
    assert!(out.path().join("002-sample-b.png").exists());
}

// 「連番でエクスポート」ボタンで、.zineのページは、描いたPNGとして書き出される。
#[test]
fn the_numbered_export_button_writes_a_zine_page_as_a_drawn_png() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, None, Some(out.path().to_path_buf()));
    let mut runner = launch_with(Some(dir.path().to_path_buf()), dialogs);

    click_and_settle(
        &mut runner,
        NUMBERED_EXPORT_BUTTON.0,
        NUMBERED_EXPORT_BUTTON.1,
    );

    assert_eq!(
        fs::read(out.path().join("001-sample.png")).unwrap(),
        DRAWN_ZINE
    );
}

// 「エクスポート」ボタンで、.zineのページは、描き手が作ったPDFのページとして書き出される。PNGの描き手は、使われない。
#[test]
fn the_export_button_writes_a_zine_page_as_the_pdf_page_of_the_drawer() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let dialogs = answering(None, Some(pdf.clone()), None);
    let drawer = ZineDrawer::new(
        |_| Err("no png for a pdf".to_string()),
        |_| Ok(zine_pdf().into()),
    );
    let mut runner = launch_drawing_with(Some(dir.path().to_path_buf()), dialogs, drawer);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert_eq!(page_sizes(&pdf), [(200., 100.)]);
}

// sss-zineの描き手では、PDFの書き出しの.zineのページは、台紙を台紙のdpiで紙の寸法にした大きさのページになる。文字は、画像ではなく、フォントを持つ文字として入る。画像のページは、300dpiでの寸法の、1画像のページのままである。
#[test]
fn the_sss_zine_drawer_exports_a_zine_page_as_a_pdf_page_with_its_text() {
    let dir = TempDir::new().unwrap();
    image::RgbImage::new(300, 600)
        .save(dir.path().join("sample-a.png"))
        .unwrap();
    let mut text = TextObject::new(
        ObjectId::new(1),
        Frame::whole(20, 20, 300, 100),
        NonZeroU32::new(40).unwrap(),
        WritingMode::HorizontalTb,
    );
    text.set_text("sample".to_owned());
    let sheet = Sheet::new(
        SheetSize::new(400, 300).unwrap(),
        vec![sss_zine_document::Object::Text(text)],
        RgbColor::new(10, 120, 230),
        None,
    );
    fs::write(
        dir.path().join("sample-b.zine"),
        sss_zine_document::write_zine(&sheet, None),
    )
    .unwrap();
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let dialogs = answering(None, Some(pdf.clone()), None);
    let mut runner = launch_drawing_with(
        Some(dir.path().to_path_buf()),
        dialogs,
        ZineDrawer::sss_zine(),
    );

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert_eq!(page_sizes(&pdf), [(72., 144.), (200., 150.)]);
    let document = Document::load(&pdf).unwrap();
    let pages: Vec<_> = document.page_iter().collect();
    assert_eq!(document.get_page_images(pages[0]).unwrap().len(), 1);
    assert_eq!(document.get_page_images(pages[1]).unwrap().len(), 0);
    assert!(document.get_page_fonts(pages[0]).unwrap().is_empty());
    assert!(!document.get_page_fonts(pages[1]).unwrap().is_empty());
    assert!(document.extract_text(&[2]).unwrap().contains("sample"));
}

fn write_text_zine(dir: &Path, name: &str, text: &str) {
    let mut object = TextObject::new(
        ObjectId::new(1),
        Frame::whole(20, 20, 360, 100),
        NonZeroU32::new(16).unwrap(),
        WritingMode::HorizontalTb,
    );
    object.set_text(text.to_owned());
    let sheet = Sheet::new(
        SheetSize::new(400, 300).unwrap(),
        vec![sss_zine_document::Object::Text(object)],
        RgbColor::new(10, 120, 230),
        None,
    );
    fs::write(dir.join(name), sss_zine_document::write_zine(&sheet, None)).unwrap();
}

fn export_pdf_with_sss_zine(dir: &Path) -> Document {
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let dialogs = answering(None, Some(pdf.clone()), None);
    let mut runner = launch_drawing_with(Some(dir.to_path_buf()), dialogs, ZineDrawer::sss_zine());
    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);
    Document::load(&pdf).unwrap()
}

fn annotations_of(document: &Document) -> Vec<Vec<&lopdf::Dictionary>> {
    let resolved = |object| document.dereference(object).unwrap().1;
    document
        .page_iter()
        .map(|page| {
            let page = document.get_dictionary(page).unwrap();
            let Ok(annotations) = page.get(b"Annots") else {
                return Vec::new();
            };
            let annotations = resolved(annotations).as_array().unwrap();
            annotations
                .iter()
                .map(|annotation| resolved(annotation).as_dict().unwrap())
                .collect()
        })
        .collect()
}

fn link_urls_of(document: &Document) -> Vec<Vec<String>> {
    annotations_of(document)
        .iter()
        .map(|annotations| {
            annotations
                .iter()
                .map(|annotation| {
                    assert_eq!(
                        annotation.get(b"Subtype").unwrap().as_name().unwrap(),
                        b"Link"
                    );
                    let action = annotation.get(b"A").unwrap();
                    let action = document.dereference(action).unwrap().1.as_dict().unwrap();
                    let url = action.get(b"URI").unwrap().as_str().unwrap();
                    String::from_utf8(url.to_vec()).unwrap()
                })
                .collect()
        })
        .collect()
}

// sss-zineの描き手では、.zineのページのテキストにあるURLは、PDFのそのページで、そのURLを開くリンクになる。画像のページには、リンクがない。
#[test]
fn the_sss_zine_drawer_exports_a_url_of_a_zine_page_as_a_link_on_that_page_and_no_link_on_an_image_page()
 {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_text_zine(dir.path(), "sample-b.zine", "see http://example.com/a now");

    let document = export_pdf_with_sss_zine(dir.path());

    let no_links: Vec<String> = Vec::new();
    assert_eq!(
        link_urls_of(&document),
        [no_links, vec!["http://example.com/a".to_owned()]]
    );
}

// .zineのページが2つあるPDFでは、それぞれのページのURLのリンクが、そのページに付く。
#[test]
fn links_of_two_zine_pages_are_each_on_their_own_page() {
    let dir = TempDir::new().unwrap();
    write_text_zine(dir.path(), "sample-a.zine", "http://example.com/a");
    write_text_zine(
        dir.path(),
        "sample-b.zine",
        "https://example.com/b と http://example.com/c",
    );

    let document = export_pdf_with_sss_zine(dir.path());

    assert_eq!(
        link_urls_of(&document),
        [
            vec!["http://example.com/a"],
            vec!["https://example.com/b", "http://example.com/c"]
        ]
    );
}

// リンクの注釈は、sss-zineがその.zineから作るPDFの注釈と、範囲もリンク先も含めて、すべて同じである。前にほかのページがあっても、変わらない。
#[test]
fn annotation_of_a_link_is_the_same_as_in_the_pdf_that_sss_zine_makes_even_after_another_page() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_text_zine(dir.path(), "sample-b.zine", "see http://example.com/a now");
    let made = sss_zine_render::render_pdf(&dir.path().join("sample-b.zine")).unwrap();
    let made = Document::load_mem(&made.into_pdf()).unwrap();

    let document = export_pdf_with_sss_zine(dir.path());

    let annotations = annotations_of(&document);
    assert_eq!(annotations[1].len(), 1);
    assert_eq!(annotations[1], annotations_of(&made)[0]);
}

// sss-zineの描き手では、PDFの書き出しでも、sss-zineが読めない.zineのページがあると、PDFは書き出されず、ダイアログは閉じ、ファイル名と理由が表示される。
#[test]
fn the_sss_zine_drawer_does_not_export_a_pdf_with_a_zine_page_that_sss_zine_cannot_read() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let dialogs = answering(None, Some(pdf.clone()), None);
    let mut runner = launch_drawing_with(
        Some(dir.path().to_path_buf()),
        dialogs,
        ZineDrawer::sss_zine(),
    );

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(!pdf.exists());
    assert_eq!(label_center(&runner, EXPORTED), None);
    assert_eq!(label_center(&runner, EXPORTING), None);
    let message = "sample.zine: the file is not a zine file, or it is broken";
    assert!(label_center(&runner, message).is_some());
}

fn export_numbered_with_sss_zine(dir: &Path, out: &Path) {
    let dialogs = answering(None, None, Some(out.to_path_buf()));
    let mut runner = launch_drawing_with(Some(dir.to_path_buf()), dialogs, ZineDrawer::sss_zine());
    click_and_settle(
        &mut runner,
        NUMBERED_EXPORT_BUTTON.0,
        NUMBERED_EXPORT_BUTTON.1,
    );
}

// sss-zineの描き手では、.zineのページは、台紙と同じ大きさで台紙の背景色のPNGとして書き出される。
#[test]
fn the_sss_zine_drawer_exports_a_zine_page_as_a_png_of_the_sheet() {
    let dir = TempDir::new().unwrap();
    let sheet = Sheet::new(
        SheetSize::new(40, 30).unwrap(),
        Vec::new(),
        RgbColor::new(10, 120, 230),
        None,
    );
    fs::write(
        dir.path().join("sample.zine"),
        sss_zine_document::write_zine(&sheet, None),
    )
    .unwrap();
    let out = TempDir::new().unwrap();

    export_numbered_with_sss_zine(dir.path(), out.path());

    let picture = image::open(out.path().join("001-sample.png"))
        .unwrap()
        .to_rgba8();
    assert_eq!(picture.dimensions(), (40, 30));
    assert_eq!(*picture.get_pixel(20, 15), image::Rgba([10, 120, 230, 255]));
}

// sss-zineの描き手では、sss-zineが読めない.zineのページは書き出されない。
#[test]
fn the_sss_zine_drawer_does_not_export_a_zine_page_that_sss_zine_cannot_read() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();

    export_numbered_with_sss_zine(dir.path(), out.path());

    assert!(!out.path().join("001-sample.png").exists());
}

// フォルダーに増えたPNGは、何もしなくても末尾のページになる。
#[test]
fn a_png_added_to_the_folder_becomes_the_last_page_by_itself() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-b.png");
    let mut runner = launch(dir.path());
    write_png(dir.path(), "sample-a.png");

    runner.poll(Duration::from_millis(50), Duration::from_millis(1500));

    let saved_order = fs::read_to_string(dir.path().join("sss-fold.json")).unwrap();
    assert!(saved_order.contains("sample-a.png"));
}

// 3枚目のページを1枚目の左へドラッグすると、先頭のページになる。
#[test]
fn dragging_a_page_before_the_first_page_makes_it_the_first() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut runner = launch(dir.path());

    runner.move_cursor((458., FIRST_ROW_Y));
    runner.press_cursor((458., FIRST_ROW_Y));
    runner.move_cursor((300., FIRST_ROW_Y));
    runner.move_cursor((30., FIRST_ROW_Y));
    runner.release_cursor((30., FIRST_ROW_Y));

    assert_eq!(
        page_names(dir.path()),
        ["sample-c.png", "sample-a.png", "sample-b.png"]
    );
}

// 外部のPNGを1枚目のページの右半分へドロップすると、1枚目と2枚目の間のページになる。
#[test]
fn dropping_an_outside_png_on_the_right_half_of_a_page_inserts_it_after_the_page() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    let outside = TempDir::new().unwrap();
    write_png(outside.path(), "sample-new.png");
    let mut runner = launch(dir.path());

    drop_files(
        &mut runner,
        150.,
        FIRST_ROW_Y,
        vec![outside.path().join("sample-new.png")],
    );

    assert_eq!(
        page_names(dir.path()),
        ["sample-a.png", "sample-new.png", "sample-b.png"]
    );
}

// 外部のPNGをページのない所へドロップすると、末尾のページになる。
#[test]
fn dropping_an_outside_png_on_the_empty_stage_appends_it() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    let outside = TempDir::new().unwrap();
    write_png(outside.path(), "sample-0.png");
    let mut runner = launch(dir.path());

    drop_files(
        &mut runner,
        400.,
        500.,
        vec![outside.path().join("sample-0.png")],
    );

    assert_eq!(
        page_names(dir.path()),
        ["sample-a.png", "sample-b.png", "sample-0.png"]
    );
}

// フォルダーを開いていないときにフォルダーをドロップすると、そのフォルダーが開かれる。
#[test]
fn dropping_a_folder_on_the_empty_window_opens_it() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let mut runner = launch_with(None, answering(None, None, None));

    drop_files(&mut runner, 400., 300., vec![dir.path().to_path_buf()]);

    assert!(dir.path().join("sss-fold.json").exists());
}

// フォルダーを開いているときに別のフォルダーをページの上へドロップすると、開くフォルダーが切り替わる。
#[test]
fn dropping_another_folder_on_a_page_switches_to_that_folder() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let other = TempDir::new().unwrap();
    write_png(other.path(), "sample-b.png");
    let outside = TempDir::new().unwrap();
    write_png(outside.path(), "sample-new.png");
    let mut runner = launch(dir.path());

    drop_files(
        &mut runner,
        150.,
        FIRST_ROW_Y,
        vec![other.path().to_path_buf()],
    );
    drop_files(
        &mut runner,
        400.,
        500.,
        vec![outside.path().join("sample-new.png")],
    );

    assert_eq!(page_names(dir.path()), ["sample-a.png"]);
    assert_eq!(page_names(other.path()), ["sample-b.png", "sample-new.png"]);
}

const ACCENT: image::Rgba<u8> = image::Rgba([0, 120, 215, 255]);
const PLACEHOLDER: image::Rgba<u8> = image::Rgba([90, 90, 90, 255]);
const PAGE_WIDTH: u32 = 180;
const BAR_WIDTH: usize = 4;

fn snapshot(runner: &mut TestingRunner) -> image::RgbaImage {
    image::load_from_memory(&runner.render())
        .unwrap()
        .to_rgba8()
}

fn accent_columns(runner: &mut TestingRunner, y: u32) -> Vec<u32> {
    let picture = snapshot(runner);
    (0..picture.width())
        .filter(|x| *picture.get_pixel(*x, y) == ACCENT)
        .collect()
}

fn drag_third_page_to(runner: &mut TestingRunner, x: f64) {
    runner.move_cursor((458., FIRST_ROW_Y));
    runner.press_cursor((458., FIRST_ROW_Y));
    runner.move_cursor((300., FIRST_ROW_Y));
    runner.move_cursor((x, FIRST_ROW_Y));
    runner.sync_and_update();
}

fn three_pages() -> TempDir {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    dir
}

// ページを1枚目の左半分の上へドラッグしている間、1枚目の左にだけ、ドロップできる印が出る。
#[test]
fn dragging_over_the_left_half_of_the_first_page_marks_only_the_gap_before_it() {
    let dir = three_pages();
    let mut runner = launch(dir.path());

    drag_third_page_to(&mut runner, 30.);

    let marked = accent_columns(&mut runner, FIRST_ROW_Y as u32 + 80);
    assert_eq!(marked.len(), BAR_WIDTH);
    assert!(marked.iter().all(|x| *x < PAGE_WIDTH / 2));
}

// ページを1枚目の右半分の上へドラッグしている間、1枚目と2枚目の間にだけ、ドロップできる印が出る。
#[test]
fn dragging_over_the_right_half_of_the_first_page_marks_only_the_gap_after_it() {
    let dir = three_pages();
    let mut runner = launch(dir.path());

    drag_third_page_to(&mut runner, 150.);

    let marked = accent_columns(&mut runner, FIRST_ROW_Y as u32 + 80);
    assert_eq!(marked.len(), BAR_WIDTH * 2);
    assert!(
        marked
            .iter()
            .all(|x| (PAGE_WIDTH / 2..PAGE_WIDTH * 3 / 2).contains(x))
    );
}

// thumbnail.jpgのない.zineのページは、暗い背景より少し明るい灰色の枠で表示される。
#[test]
fn a_zine_page_without_a_thumbnail_is_shown_as_a_grey_box() {
    let dir = TempDir::new().unwrap();
    let mut zip = ZipWriter::new(File::create(dir.path().join("sample.zine")).unwrap());
    zip.start_file("manifest.json", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"{}").unwrap();
    zip.finish().unwrap();
    let mut runner = launch(dir.path());

    let picture = snapshot(&mut runner);

    assert_eq!(*picture.get_pixel(40, FIRST_ROW_Y as u32 - 40), PLACEHOLDER);
}

// ダイアログ、zineの描き手、アプリの終わらせ方、ブラウザー、ファイルの開き手は、コピーとは等しく、別に作ったものとは等しくない。
#[test]
fn dialogs_zine_drawers_app_exits_browsers_and_file_openers_equal_their_clones_and_nothing_else() {
    let dialogs = answering(None, None, None);
    let drawer = ZineDrawer::new(|_| Ok(Vec::new().into()), |_| Ok(Vec::new().into()));

    assert!(dialogs == dialogs.clone());
    assert!(dialogs != answering(None, None, None));
    assert!(drawer == drawer.clone());
    assert!(drawer != ZineDrawer::new(|_| Ok(Vec::new().into()), |_| Ok(Vec::new().into())));
    let exit = AppExit::new(|| {});
    assert!(exit == exit.clone());
    assert!(exit != AppExit::new(|| {}));
    let browser = Browser::new(|_| {});
    assert!(browser == browser.clone());
    assert!(browser != Browser::new(|_| {}));
    let opener = FileOpener::new(|_| {});
    assert!(opener == opener.clone());
    assert!(opener != FileOpener::new(|_| {}));
}

// ドラッグ中にページの上から何もない所へ出ると、ドロップできる印が消える。
#[test]
fn dragging_off_the_pages_removes_the_mark() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    drag_third_page_to(&mut runner, 30.);

    runner.move_cursor((400., 500.));
    runner.sync_and_update();

    assert!(accent_columns(&mut runner, FIRST_ROW_Y as u32 + 80).is_empty());
}

const DROP_HINT: &str = "画像や.zineファイルを含むフォルダーをここへドロップしてください";

fn drop_hint_center(runner: &TestingRunner) -> Option<(f32, f32)> {
    runner.find(|node, element| {
        let label = Label::try_downcast(element)?;
        (label.text == DROP_HINT).then(|| {
            let center = node.layout().area.center();
            (center.x, center.y)
        })
    })
}

// フォルダーを開いていないとき、ドロップを促す文がステージの中央に表示される。
#[test]
fn the_drop_hint_is_shown_at_the_center_of_the_stage_while_no_folder_is_open() {
    let runner = launch_with(None, answering(None, None, None));

    let (x, y) = drop_hint_center(&runner).unwrap();

    assert!((x - 400.).abs() < 1., "x: {x}");
    assert!((250. ..350.).contains(&y), "y: {y}");
}

// フォルダーを開くと、ドロップを促す文は表示されなくなる。空のフォルダーでも同じである。
#[test]
fn the_drop_hint_is_not_shown_after_a_folder_is_opened() {
    let dir = TempDir::new().unwrap();
    let mut runner = launch_with(None, answering(None, None, None));

    drop_files(&mut runner, 400., 300., vec![dir.path().to_path_buf()]);

    assert_eq!(drop_hint_center(&runner), None);
}

// PNG、JPEG、BMP、GIF、WebPのページは、どれも画像がサムネイルとして表示される。
#[test]
fn image_pages_of_every_format_show_their_pictures_as_thumbnails() {
    for name in [
        "sample.png",
        "sample.jpg",
        "sample.bmp",
        "sample.gif",
        "sample.webp",
    ] {
        let dir = TempDir::new().unwrap();
        image::RgbaImage::from_pixel(90, 90, image::Rgba([220, 0, 0, 255]))
            .save(dir.path().join(name))
            .or_else(|_| {
                image::RgbImage::from_pixel(90, 90, image::Rgb([220, 0, 0]))
                    .save(dir.path().join(name))
            })
            .unwrap();
        let mut runner = launch(dir.path());
        runner.poll(Duration::from_millis(10), Duration::from_millis(300));

        let image::Rgba([red, green, blue, _]) =
            *snapshot(&mut runner).get_pixel(PAGE_WIDTH / 2, FIRST_ROW_Y as u32);

        assert!(
            red > 180 && green < 60 && blue < 60,
            "{name}: {red} {green} {blue}"
        );
    }
}

const EXPORTING: &str = "書き出しています…";
const EXPORTED: &str = "できました！";

fn label_center(runner: &TestingRunner, text: &str) -> Option<(f64, f64)> {
    runner.find(|node, element| {
        let label = Label::try_downcast(element)?;
        (label.text == text).then(|| {
            let center = node.layout().area.center();
            (f64::from(center.x), f64::from(center.y))
        })
    })
}

fn launch_exporting_pdf(dir: &Path, pdf: &Path) -> TestingRunner {
    let dialogs = answering(None, Some(pdf.to_path_buf()), None);
    launch_with(Some(dir.to_path_buf()), dialogs)
}

// PDFの書き出しが終わると、「できました！」とOKボタンのダイアログが表示される。
#[test]
fn a_dialog_with_an_ok_button_says_done_when_the_pdf_export_ends() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let mut runner = launch_exporting_pdf(dir.path(), &pdf);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(pdf.exists());
    assert!(label_center(&runner, EXPORTED).is_some());
    assert!(label_center(&runner, "OK").is_some());
    assert_eq!(label_center(&runner, EXPORTING), None);
}

// 連番の書き出しが終わったときも、「できました！」のダイアログが表示される。
#[test]
fn the_dialog_says_done_when_the_numbered_export_ends() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, None, Some(out.path().to_path_buf()));
    let mut runner = launch_with(Some(dir.path().to_path_buf()), dialogs);

    click_and_settle(
        &mut runner,
        NUMBERED_EXPORT_BUTTON.0,
        NUMBERED_EXPORT_BUTTON.1,
    );

    assert!(out.path().join("001-sample-a.png").exists());
    assert!(label_center(&runner, EXPORTED).is_some());
}

// OKボタンを押すと、ダイアログが閉じる。
#[test]
fn pressing_ok_closes_the_done_dialog() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let out = TempDir::new().unwrap();
    let mut runner = launch_exporting_pdf(dir.path(), &out.path().join("pages.pdf"));
    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    let (x, y) = label_center(&runner, "OK").unwrap();
    click_and_settle(&mut runner, x, y);

    assert_eq!(label_center(&runner, EXPORTED), None);
}

// 書き出しの途中は、済んだページ数と全体のページ数のダイアログが表示され、「できました！」はまだ表示されない。
#[test]
fn a_progress_dialog_is_shown_while_the_export_runs() {
    let dir = TempDir::new().unwrap();
    for name in ["sample-a.png", "sample-b.png", "sample-c.png"] {
        write_png(dir.path(), name);
    }
    let out = TempDir::new().unwrap();
    let mut runner = launch_exporting_pdf(dir.path(), &out.path().join("pages.pdf"));
    runner.click_cursor(EXPORT_BUTTON);

    let mut seen_running = false;
    let mut seen_count = false;
    for _ in 0..500 {
        runner.poll_n(Duration::from_millis(1), 1);
        if label_center(&runner, EXPORTED).is_some() {
            break;
        }
        seen_running |= label_center(&runner, EXPORTING).is_some();
        seen_count |= ["0 / 3", "1 / 3", "2 / 3", "3 / 3"]
            .iter()
            .any(|count| label_center(&runner, count).is_some());
    }

    assert!(seen_running);
    assert!(seen_count);
    assert!(label_center(&runner, EXPORTED).is_some());
}

// ダイアログが出ている間は、後ろのボタンを押しても、書き出しは始まらない。
#[test]
fn pressing_a_button_behind_the_dialog_does_not_start_an_export() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let out = TempDir::new().unwrap();
    let numbered = TempDir::new().unwrap();
    let dialogs = answering(
        None,
        Some(out.path().join("pages.pdf")),
        Some(numbered.path().to_path_buf()),
    );
    let mut runner = launch_with(Some(dir.path().to_path_buf()), dialogs);
    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    click_and_settle(
        &mut runner,
        NUMBERED_EXPORT_BUTTON.0,
        NUMBERED_EXPORT_BUTTON.1,
    );

    assert!(!numbered.path().join("001-sample-a.png").exists());
}

// 書き出しに失敗すると、ダイアログは閉じ、「できました！」は表示されない。
#[test]
fn a_failed_export_closes_the_dialog_without_saying_done() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, Some(out.path().join("pages.pdf")), None);
    let drawer = ZineDrawer::new(
        |_| Err("cannot draw a png".to_string()),
        |_| Err("cannot draw".to_string()),
    );
    let mut runner = launch_drawing_with(Some(dir.path().to_path_buf()), dialogs, drawer);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert_eq!(label_center(&runner, EXPORTED), None);
    assert_eq!(label_center(&runner, EXPORTING), None);
    assert!(label_center(&runner, "sample.zine: cannot draw").is_some());
}

const FILE_MENU: &str = "ファイル";
const ABOUT_ITEM: &str = "このアプリについて";
const QUIT_ITEM: &str = "終了";

fn click_label(runner: &mut TestingRunner, text: &str) {
    let (x, y) = label_center(runner, text).unwrap_or_else(|| panic!("no label {text}"));
    click_and_settle(runner, x, y);
}

// 「ファイル」メニューを開くと、「このアプリについて」と「終了」が表示される。
#[test]
fn the_file_menu_shows_about_and_quit() {
    let mut runner = launch_with(None, answering(None, None, None));

    click_label(&mut runner, FILE_MENU);

    assert!(label_center(&runner, ABOUT_ITEM).is_some());
    assert!(label_center(&runner, QUIT_ITEM).is_some());
}

const APP_URL: &str = "https://github.com/sosuisen/sss-fold/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";

fn open_about(runner: &mut TestingRunner) {
    click_label(runner, FILE_MENU);
    click_label(runner, ABOUT_ITEM);
}

// 「このアプリについて」を選ぶと、アプリの名前と今のバージョン、URL、著作権とOKボタンのダイアログが表示される。
#[test]
fn about_shows_the_name_version_url_and_copyright_of_the_app() {
    let mut runner = launch_with(None, answering(None, None, None));

    open_about(&mut runner);

    let title = format!("sss-fold ver.{}", env!("CARGO_PKG_VERSION"));
    assert!(label_center(&runner, &title).is_some(), "{title}");
    assert!(label_center(&runner, APP_URL).is_some());
    assert!(label_center(&runner, COPYRIGHT).is_some());
    assert!(label_center(&runner, "OK").is_some());
}

// 「このアプリについて」のダイアログは、OKボタンで閉じる。
#[test]
fn pressing_ok_closes_the_about_dialog() {
    let mut runner = launch_with(None, answering(None, None, None));
    open_about(&mut runner);

    click_label(&mut runner, "OK");

    assert!(label_center(&runner, COPYRIGHT).is_none());
}

// 「終了」を選ぶと、アプリが終わる。
#[test]
fn quit_ends_the_app() {
    let exits = Rc::new(Cell::new(0));
    let exit = AppExit::new({
        let exits = exits.clone();
        move || exits.set(exits.get() + 1)
    });
    let drawer = fake_drawer();
    let mut runner = launch_exiting_with(None, answering(None, None, None), drawer, exit);

    click_label(&mut runner, FILE_MENU);
    click_label(&mut runner, QUIT_ITEM);

    assert_eq!(exits.get(), 1);
}

// メニューの外を押すと、ファイルメニューが閉じる。
#[test]
fn pressing_outside_the_file_menu_closes_it() {
    let mut runner = launch_with(None, answering(None, None, None));
    click_label(&mut runner, FILE_MENU);

    click_and_settle(&mut runner, 600., 400.);

    assert!(label_center(&runner, ABOUT_ITEM).is_none());
}

// Escキーを押すと、ファイルメニューが閉じる。
#[test]
fn escape_closes_the_file_menu() {
    let mut runner = launch_with(None, answering(None, None, None));
    click_label(&mut runner, FILE_MENU);

    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();

    assert!(label_center(&runner, ABOUT_ITEM).is_none());
}

// 「このアプリについて」のURLを押すと、そのURLがブラウザーで開かれる。
#[test]
fn pressing_the_url_in_about_opens_it_in_the_browser() {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let browser = Browser::new({
        let opened = opened.clone();
        move |url| opened.borrow_mut().push(url.to_owned())
    });
    let drawer = fake_drawer();
    let mut runner = launch_with_os(
        None,
        answering(None, None, None),
        drawer,
        AppExit::new(|| {}),
        browser,
        FileOpener::new(|_| {}),
    );
    open_about(&mut runner);

    click_label(&mut runner, APP_URL);

    assert_eq!(*opened.borrow(), [APP_URL]);
}

type Area = (f32, f32, f32, f32);

fn label_area(runner: &TestingRunner, text: &str) -> Area {
    runner
        .find(|node, element| {
            let label = Label::try_downcast(element)?;
            (label.text == text).then(|| {
                let area = node.layout().area;
                (area.min_x(), area.min_y(), area.max_x(), area.max_y())
            })
        })
        .unwrap_or_else(|| panic!("no label {text}"))
}

fn rgb_at(picture: &image::RgbaImage, x: f32, y: f32) -> [u8; 3] {
    let pixel = picture.get_pixel(x as u32, y as u32);
    [pixel[0], pixel[1], pixel[2]]
}

fn is_dark(color: [u8; 3]) -> bool {
    color.iter().all(|&channel| channel < 100)
}

fn lightest_in(picture: &image::RgbaImage, (left, top, right, bottom): Area) -> u8 {
    let mut lightest = 0;
    for y in top as u32..bottom as u32 {
        for x in left as u32..right as u32 {
            let pixel = picture.get_pixel(x, y);
            lightest = lightest.max(pixel[0].min(pixel[1]).min(pixel[2]));
        }
    }
    lightest
}

fn assert_dark_with_light_characters(picture: &image::RgbaImage, label: Area) {
    let (left, top, _, bottom) = label;
    let background = rgb_at(picture, left - 4., (top + bottom) / 2.);
    assert!(is_dark(background), "background {background:?}");
    let lightest = lightest_in(picture, label);
    assert!(lightest > 200, "lightest {lightest}");
}

// 「このアプリについて」のダイアログは、暗い背景で塗られ、文字は明るい色で描かれる。
#[test]
fn about_dialog_is_dark_and_its_characters_are_light() {
    let mut runner = launch_with(None, answering(None, None, None));
    open_about(&mut runner);

    let picture = snapshot(&mut runner);

    assert_dark_with_light_characters(&picture, label_area(&runner, COPYRIGHT));
}

// ツールバーとステージは、暗い背景で塗られ、文字は明るい色で描かれる。
#[test]
fn toolbar_and_stage_are_dark_and_their_characters_are_light() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let mut runner = launch(dir.path());
    runner.poll(Duration::from_millis(10), Duration::from_millis(100));

    let picture = snapshot(&mut runner);

    let status = dir.path().display().to_string();
    assert_dark_with_light_characters(&picture, label_area(&runner, &status));
    assert_dark_with_light_characters(&picture, label_area(&runner, "sample-a.png"));
}

// フォルダーを開いていないときの案内は、暗いステージの上で読める明るさで描かれる。
#[test]
fn drop_hint_is_drawn_light_on_the_dark_stage() {
    let mut runner = launch_with(None, answering(None, None, None));

    let picture = snapshot(&mut runner);

    let lightest = lightest_in(&picture, label_area(&runner, DROP_HINT));
    assert!(lightest > 150, "lightest {lightest}");
}

// ドラッグ中にカーソルに付いて動くページ名の札は、暗い背景で塗られ、文字は明るい色で描かれる。
#[test]
fn drag_label_is_dark_and_its_characters_are_light() {
    let dir = three_pages();
    let mut runner = launch(dir.path());

    drag_third_page_to(&mut runner, 400.);

    let picture = snapshot(&mut runner);
    let labels = runner.find_many(|node, element| {
        let label = Label::try_downcast(element)?;
        (label.text == "sample-c.png").then(|| {
            let area = node.layout().area;
            (area.min_x(), area.min_y(), area.max_x(), area.max_y())
        })
    });
    let drag_label = labels
        .iter()
        .copied()
        .find(|&(_, top, ..)| (top - FIRST_ROW_Y as f32).abs() < 40.)
        .unwrap_or_else(|| panic!("no label that follows the cursor: {labels:?}"));
    assert_dark_with_light_characters(&picture, drag_label);
}

// 「このアプリについて」のURLのリンクは、暗いダイアログの上で読める、明るい青で描かれる。
#[test]
fn link_in_about_is_drawn_in_a_light_blue() {
    let mut runner = launch_with(None, answering(None, None, None));
    open_about(&mut runner);

    let picture = snapshot(&mut runner);

    let lightest = lightest_in(&picture, label_area(&runner, APP_URL));
    assert!(lightest > 90, "lightest {lightest}");
}

// 「ファイル」のメニューの中は、ダイアログの背景より明るい色で塗られる。
#[test]
fn file_menu_is_brighter_than_the_dialog() {
    let mut runner = launch_with(None, answering(None, None, None));
    open_about(&mut runner);
    let picture = snapshot(&mut runner);
    let (left, top, _, bottom) = label_area(&runner, COPYRIGHT);
    let dialog = rgb_at(&picture, left - 4., (top + bottom) / 2.);
    let mut runner = launch_with(None, answering(None, None, None));

    click_label(&mut runner, FILE_MENU);

    let picture = snapshot(&mut runner);
    let (left, top, _, bottom) = label_area(&runner, ABOUT_ITEM);
    let inside = rgb_at(&picture, left - 4., (top + bottom) / 2.);
    assert!(
        inside
            .iter()
            .zip(dialog)
            .all(|(&menu, dialog)| menu > dialog),
        "menu {inside:?}, dialog {dialog:?}"
    );
}

const MISSING_FONTS: &str = "次のフォントが見つからなかったので、別のフォントで描きました。";

fn drawer_missing(fonts: &'static [&'static str]) -> ZineDrawer {
    let names = || fonts.iter().map(ToString::to_string).collect::<Vec<_>>();
    ZineDrawer::new(
        move |_| Ok(Drawn::new(DRAWN_ZINE.to_vec(), names())),
        move |_| Ok(Drawn::new(zine_pdf(), names())),
    )
}

// PDFの書き出しで、.zineのフォントが機械になかったときは、「できました！」のダイアログに、その知らせとフォントの名前が表示される。
#[test]
fn the_done_dialog_of_the_pdf_export_names_the_fonts_that_were_missing() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, Some(out.path().join("pages.pdf")), None);
    let drawer = drawer_missing(&["Sample Font B", "Sample Font A"]);
    let mut runner = launch_drawing_with(Some(dir.path().to_path_buf()), dialogs, drawer);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(label_center(&runner, EXPORTED).is_some());
    assert!(label_center(&runner, MISSING_FONTS).is_some());
    let (_, first) = label_center(&runner, "Sample Font A").unwrap();
    let (_, second) = label_center(&runner, "Sample Font B").unwrap();
    assert!(first < second);
}

// 連番の書き出しでも、機械になかったフォントの名前が表示される。
#[test]
fn the_done_dialog_of_the_numbered_export_names_the_fonts_that_were_missing() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, None, Some(out.path().to_path_buf()));
    let drawer = drawer_missing(&["Sample Font A"]);
    let mut runner = launch_drawing_with(Some(dir.path().to_path_buf()), dialogs, drawer);

    click_and_settle(
        &mut runner,
        NUMBERED_EXPORT_BUTTON.0,
        NUMBERED_EXPORT_BUTTON.1,
    );

    assert!(label_center(&runner, MISSING_FONTS).is_some());
    assert!(label_center(&runner, "Sample Font A").is_some());
}

fn count_labels(runner: &TestingRunner, text: &str) -> usize {
    runner
        .find_many(|_, element| {
            let label = Label::try_downcast(element)?;
            (label.text == text).then_some(())
        })
        .len()
}

// 同じフォントが何ページかでなかったときも、その名前は1回だけ表示される。
#[test]
fn a_font_missing_on_several_pages_is_named_once() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample-a.zine");
    write_zine(dir.path(), "sample-b.zine");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, Some(out.path().join("pages.pdf")), None);
    let drawer = drawer_missing(&["Sample Font A"]);
    let mut runner = launch_drawing_with(Some(dir.path().to_path_buf()), dialogs, drawer);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert_eq!(count_labels(&runner, "Sample Font A"), 1);
}

// すべてのフォントが機械にあったときは、フォントの知らせは表示されない。
#[test]
fn the_done_dialog_says_nothing_about_fonts_when_none_was_missing() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let mut runner = launch_exporting_pdf(dir.path(), &out.path().join("pages.pdf"));

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(label_center(&runner, EXPORTED).is_some());
    assert_eq!(label_center(&runner, MISSING_FONTS), None);
}

// フォントがなかった書き出しのあとで、フォントがそろった書き出しをすると、前の知らせは残らない。
#[test]
fn the_notice_of_an_earlier_export_does_not_stay_in_the_next_done_dialog() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample.zine");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, Some(out.path().join("pages.pdf")), None);
    let calls = Rc::new(Cell::new(0));
    let drawer = ZineDrawer::new(
        |_| Ok(DRAWN_ZINE.to_vec().into()),
        move |_| {
            calls.set(calls.get() + 1);
            let fonts = if calls.get() == 1 {
                vec!["Sample Font A".to_string()]
            } else {
                Vec::new()
            };
            Ok(Drawn::new(zine_pdf(), fonts))
        },
    );
    let mut runner = launch_drawing_with(Some(dir.path().to_path_buf()), dialogs, drawer);
    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);
    assert!(label_center(&runner, MISSING_FONTS).is_some());
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));
    let (x, y) = label_center(&runner, "OK").unwrap();
    click_and_settle(&mut runner, x, y);
    assert_eq!(label_center(&runner, EXPORTED), None);
    runner.poll(Duration::from_millis(10), Duration::from_millis(300));

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(label_center(&runner, EXPORTED).is_some());
    assert_eq!(label_center(&runner, MISSING_FONTS), None);
    assert_eq!(label_center(&runner, "Sample Font A"), None);
}

fn write_zine_with_font(dir: &Path, name: &str, family: &str) {
    let mut text = TextObject::new(
        ObjectId::new(1),
        Frame::whole(20, 20, 300, 100),
        NonZeroU32::new(40).unwrap(),
        WritingMode::HorizontalTb,
    );
    text.set_text("sample".to_owned());
    text.set_font_family(Some(family.to_owned()));
    let sheet = Sheet::new(
        SheetSize::new(400, 300).unwrap(),
        vec![sss_zine_document::Object::Text(text)],
        RgbColor::new(255, 255, 255),
        None,
    );
    fs::write(dir.join(name), sss_zine_document::write_zine(&sheet, None)).unwrap();
}

const NO_SUCH_FONT: &str = "No Such Sample Font 0";

// sss-zineの描き手では、PDFの書き出しで、.zineが指すフォントが機械にないと、その名前が表示される。
#[test]
fn the_sss_zine_drawer_names_a_font_that_the_machine_does_not_have_in_the_pdf_export() {
    let dir = TempDir::new().unwrap();
    write_zine_with_font(dir.path(), "sample.zine", NO_SUCH_FONT);
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, Some(out.path().join("pages.pdf")), None);
    let mut runner = launch_drawing_with(
        Some(dir.path().to_path_buf()),
        dialogs,
        ZineDrawer::sss_zine(),
    );

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(label_center(&runner, NO_SUCH_FONT).is_some());
}

// sss-zineの描き手では、連番の書き出しでも、機械にないフォントの名前が表示される。
#[test]
fn the_sss_zine_drawer_names_a_font_that_the_machine_does_not_have_in_the_numbered_export() {
    let dir = TempDir::new().unwrap();
    write_zine_with_font(dir.path(), "sample.zine", NO_SUCH_FONT);
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, None, Some(out.path().to_path_buf()));
    let mut runner = launch_drawing_with(
        Some(dir.path().to_path_buf()),
        dialogs,
        ZineDrawer::sss_zine(),
    );

    click_and_settle(
        &mut runner,
        NUMBERED_EXPORT_BUTTON.0,
        NUMBERED_EXPORT_BUTTON.1,
    );

    assert!(label_center(&runner, NO_SUCH_FONT).is_some());
}

// ページごとに別のフォントがなかったときは、すべてのページのフォントの名前が表示される。
#[test]
fn the_fonts_missing_on_different_pages_are_all_named() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample-a.zine");
    write_zine(dir.path(), "sample-b.zine");
    write_png(dir.path(), "sample-c.png");
    let out = TempDir::new().unwrap();
    let dialogs = answering(None, Some(out.path().join("pages.pdf")), None);
    let drawer = ZineDrawer::new(
        |_| Ok(DRAWN_ZINE.to_vec().into()),
        |path| {
            let font = if path.ends_with("sample-a.zine") {
                "Sample Font A"
            } else {
                "Sample Font B"
            };
            Ok(Drawn::new(zine_pdf(), vec![font.to_string()]))
        },
    );
    let mut runner = launch_drawing_with(Some(dir.path().to_path_buf()), dialogs, drawer);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(label_center(&runner, "Sample Font A").is_some());
    assert!(label_center(&runner, "Sample Font B").is_some());
}

const FIRST_PAGE: (f64, f64) = (90., FIRST_ROW_Y);

fn launch_recording_opened_files(dir: &Path) -> (TestingRunner, Rc<RefCell<Vec<PathBuf>>>) {
    let opened = Rc::new(RefCell::new(Vec::new()));
    let opener = FileOpener::new({
        let opened = opened.clone();
        move |path| opened.borrow_mut().push(path.to_path_buf())
    });
    let runner = launch_with_os(
        Some(dir.to_path_buf()),
        answering(None, None, None),
        fake_drawer(),
        AppExit::new(|| {}),
        Browser::new(|_| {}),
        opener,
    );
    (runner, opened)
}

// ページをダブルクリックすると、そのページのファイルが開き手に渡される。
#[test]
fn double_clicking_a_page_opens_its_file() {
    let dir = three_pages();
    let (mut runner, opened) = launch_recording_opened_files(dir.path());

    runner.click_cursor(FIRST_PAGE);
    runner.click_cursor(FIRST_PAGE);

    assert_eq!(*opened.borrow(), [dir.path().join("sample-a.png")]);
}

// ページを1回クリックしただけでは、ファイルは開かれない。
#[test]
fn clicking_a_page_once_opens_nothing() {
    let dir = three_pages();
    let (mut runner, opened) = launch_recording_opened_files(dir.path());

    runner.click_cursor(FIRST_PAGE);

    assert!(opened.borrow().is_empty());
}

// 別々のページを続けて1回ずつクリックしても、ファイルは開かれない。
#[test]
fn clicking_two_pages_once_each_opens_nothing() {
    let dir = three_pages();
    let (mut runner, opened) = launch_recording_opened_files(dir.path());

    runner.click_cursor(FIRST_PAGE);
    runner.click_cursor((FIRST_PAGE.0 + 180., FIRST_PAGE.1));

    assert!(opened.borrow().is_empty());
}

const RENAME_ITEM: &str = "ファイル名を変更";
const CANCEL: &str = "キャンセル";
const NAME_TAKEN: &str = "同じ名前のファイルがあります";
const NAME_INVALID: &str = "名前が空か、ファイル名に使えない文字があります";
const POPUP_FADE: Duration = Duration::from_millis(400);

fn right_click(runner: &mut TestingRunner, cursor: (f64, f64)) {
    runner.move_cursor(cursor);
    for name in [MouseEventName::MouseDown, MouseEventName::MouseUp] {
        runner.send_event(PlatformEvent::Mouse {
            name,
            cursor: cursor.into(),
            button: Some(MouseButton::Right),
        });
        runner.sync_and_update();
    }
}

fn open_rename_dialog(runner: &mut TestingRunner, page: (f64, f64)) {
    right_click(runner, page);
    click_label(runner, RENAME_ITEM);
}

fn replace_name(runner: &mut TestingRunner, name: &str) {
    runner.send_event(PlatformEvent::Keyboard {
        name: KeyboardEventName::KeyDown,
        key: Key::Character("a".into()),
        code: Code::KeyA,
        modifiers: Modifiers::CONTROL,
    });
    runner.sync_and_update();
    runner.write_text(name);
}

fn press_enter(runner: &mut TestingRunner) {
    runner.press_key(Key::Named(NamedKey::Enter));
    runner.poll(Duration::from_millis(10), Duration::from_millis(100));
}

// ページを右クリックすると、「ファイル名を変更」のメニューが出る。
#[test]
fn right_clicking_a_page_shows_the_rename_menu() {
    let dir = three_pages();
    let mut runner = launch(dir.path());

    right_click(&mut runner, FIRST_PAGE);

    assert!(label_center(&runner, RENAME_ITEM).is_some());
}

// ページのない所を右クリックしても、メニューは出ない。
#[test]
fn right_clicking_the_empty_stage_shows_no_menu() {
    let dir = three_pages();
    let mut runner = launch(dir.path());

    right_click(&mut runner, (600., 500.));

    assert!(label_center(&runner, RENAME_ITEM).is_none());
}

// メニューの「ファイル名を変更」を選ぶと、メニューが閉じ、拡張子とOKとキャンセルのあるダイアログが出る。
#[test]
fn choosing_rename_closes_the_menu_and_shows_a_dialog_with_the_extension_ok_and_cancel() {
    let dir = three_pages();
    let mut runner = launch(dir.path());

    open_rename_dialog(&mut runner, FIRST_PAGE);

    assert_eq!(count_labels(&runner, RENAME_ITEM), 1);
    assert!(label_center(&runner, ".png").is_some());
    assert!(label_center(&runner, "OK").is_some());
    assert!(label_center(&runner, CANCEL).is_some());
}

// ダイアログの入力欄には、今の名前から拡張子を除いたものが入っている。文字を打つと、その名前に足される。
#[test]
fn the_rename_dialog_starts_with_the_name_without_the_extension() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);

    runner.write_text("#");
    click_label(&mut runner, "OK");

    let renamed = page_names(dir.path())[0].clone();
    assert_ne!(renamed, "sample-a.png");
    assert_eq!(renamed.replace('#', ""), "sample-a.png");
}

// 名前を入れてOKを押すと、ファイルの名前が変わり、ページの位置は変わらず、ページの下の名前も変わって、ダイアログが閉じる。
#[test]
fn pressing_ok_renames_the_file_and_the_label_of_the_page_and_closes_the_dialog() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, (FIRST_PAGE.0 + 180., FIRST_PAGE.1));

    replace_name(&mut runner, "sample-z");
    click_label(&mut runner, "OK");

    assert!(dir.path().join("sample-z.png").exists());
    assert!(!dir.path().join("sample-b.png").exists());
    assert_eq!(
        page_names(dir.path()),
        ["sample-a.png", "sample-z.png", "sample-c.png"]
    );
    assert!(label_center(&runner, "sample-z.png").is_some());
    assert!(label_center(&runner, CANCEL).is_none());
}

// Enterキーでも、名前が決まる。
#[test]
fn the_enter_key_renames_the_file() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);

    replace_name(&mut runner, "sample-z");
    press_enter(&mut runner);

    assert!(dir.path().join("sample-z.png").exists());
    assert!(label_center(&runner, CANCEL).is_none());
}

// キャンセルを押すと、ダイアログが閉じ、ファイルの名前は変わらない。
#[test]
fn pressing_cancel_closes_the_dialog_without_renaming() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);
    replace_name(&mut runner, "sample-z");

    click_label(&mut runner, CANCEL);

    assert!(dir.path().join("sample-a.png").exists());
    assert!(!dir.path().join("sample-z.png").exists());
    assert!(label_center(&runner, CANCEL).is_none());
}

// Escキーを押すと、ダイアログが閉じ、ファイルの名前は変わらない。
#[test]
fn the_escape_key_closes_the_dialog_without_renaming() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);
    replace_name(&mut runner, "sample-z");

    runner.press_key(Key::Named(NamedKey::Escape));
    runner.sync_and_update();

    assert!(dir.path().join("sample-a.png").exists());
    assert!(label_center(&runner, CANCEL).is_none());
}

// 同じ名前のファイルがあるときは、ダイアログにその知らせが出て、ダイアログは閉じず、ファイルは変わらない。
#[test]
fn a_taken_name_is_told_in_the_dialog_which_stays_open() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);

    replace_name(&mut runner, "sample-b");
    click_label(&mut runner, "OK");

    assert!(label_center(&runner, NAME_TAKEN).is_some());
    assert!(label_center(&runner, CANCEL).is_some());
    assert_eq!(
        page_names(dir.path()),
        ["sample-a.png", "sample-b.png", "sample-c.png"]
    );
}

// ファイル名に使えない文字のある名前では、ダイアログにその知らせが出て、ダイアログは閉じない。
#[test]
fn a_name_with_a_forbidden_character_is_told_in_the_dialog_which_stays_open() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);

    replace_name(&mut runner, "sample?");
    click_label(&mut runner, "OK");

    assert!(label_center(&runner, NAME_INVALID).is_some());
    assert!(label_center(&runner, CANCEL).is_some());
}

// 前の知らせは、ダイアログを開き直すと残らない。
#[test]
fn the_notice_does_not_stay_when_the_dialog_opens_again() {
    let dir = three_pages();
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);
    replace_name(&mut runner, "sample-b");
    click_label(&mut runner, "OK");
    click_label(&mut runner, CANCEL);
    runner.poll(Duration::from_millis(10), POPUP_FADE);

    open_rename_dialog(&mut runner, FIRST_PAGE);

    assert!(label_center(&runner, NAME_TAKEN).is_none());
}

// .zineのページも、名前を変えられる。拡張子は.zineのままである。
#[test]
fn a_zine_page_is_renamed_with_its_extension_kept() {
    let dir = TempDir::new().unwrap();
    write_zine(dir.path(), "sample-a.zine");
    let mut runner = launch(dir.path());
    open_rename_dialog(&mut runner, FIRST_PAGE);

    replace_name(&mut runner, "sample-z");
    click_label(&mut runner, "OK");

    assert_eq!(page_names(dir.path()), ["sample-z.zine"]);
}
