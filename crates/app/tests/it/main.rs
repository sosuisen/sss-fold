//! Headless tests of the app window.

use std::{
    fs,
    path::{Path, PathBuf},
};

use std::time::Duration;

use freya_testing::prelude::*;
use sss_fold::Dialogs;
use tempfile::TempDir;

const FIRST_ROW_Y: f64 = 150.;
const OPEN_BUTTON: (f64, f64) = (60., 25.);
const EXPORT_BUTTON: (f64, f64) = (180., 25.);

fn write_png(dir: &Path, name: &str) {
    image::RgbImage::new(2, 3).save(dir.join(name)).unwrap();
}

fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn drop_files(runner: &mut TestingRunner, x: f64, y: f64, file_paths: Vec<PathBuf>) {
    runner.send_event(PlatformEvent::File {
        name: FileEventName::FileDrop,
        cursor: (x, y).into(),
        file_paths,
    });
    runner.sync_and_update();
}

fn answering(folder: Option<PathBuf>, pdf: Option<PathBuf>) -> Dialogs {
    Dialogs::new(
        move || {
            let folder = folder.clone();
            async move { folder }
        },
        move || {
            let pdf = pdf.clone();
            async move { pdf }
        },
    )
}

fn launch_with(initial_dir: Option<PathBuf>, dialogs: Dialogs) -> TestingRunner {
    let (mut runner, ()) = TestingRunner::new(
        move || sss_fold::app(initial_dir.clone(), dialogs.clone()),
        (800., 600.).into(),
        |_| {},
        1.,
    );
    runner.sync_and_update();
    runner
}

fn launch(dir: &Path) -> TestingRunner {
    launch_with(Some(dir.to_path_buf()), answering(None, None))
}

fn click_and_settle(runner: &mut TestingRunner, x: f64, y: f64) {
    runner.click_cursor((x, y));
    runner.poll(Duration::from_millis(10), Duration::from_millis(100));
}

// 「フォルダーを開く」ボタンで選んだフォルダーのPNGに、連番が付く。
#[test]
fn the_open_button_numbers_the_png_files_of_the_chosen_folder() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let dialogs = answering(Some(dir.path().to_path_buf()), None);
    let mut runner = launch_with(None, dialogs);

    click_and_settle(&mut runner, OPEN_BUTTON.0, OPEN_BUTTON.1);

    assert_eq!(file_names(dir.path()), ["000-sample-a.png"]);
}

// 「エクスポート」ボタンで選んだ保存先に、PDFが書き出される。
#[test]
fn the_export_button_writes_a_pdf_to_the_chosen_file() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let out = TempDir::new().unwrap();
    let pdf = out.path().join("pages.pdf");
    let dialogs = answering(None, Some(pdf.clone()));
    let mut runner = launch_with(Some(dir.path().to_path_buf()), dialogs);

    click_and_settle(&mut runner, EXPORT_BUTTON.0, EXPORT_BUTTON.1);

    assert!(fs::read(&pdf).unwrap().starts_with(b"%PDF"));
}

// フォルダーに増えたPNGは、何もしなくても末尾のページになり、連番が付く。
#[test]
fn a_png_added_to_the_folder_becomes_the_last_page_by_itself() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-b.png");
    let mut runner = launch(dir.path());
    write_png(dir.path(), "sample-a.png");

    runner.poll(Duration::from_millis(50), Duration::from_millis(1500));

    assert_eq!(
        file_names(dir.path()),
        ["000-sample-b.png", "001-sample-a.png"]
    );
}

// 3枚目のページを1枚目の左へドラッグすると、先頭のページになり、連番が変わる。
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
        file_names(dir.path()),
        ["000-sample-c.png", "001-sample-a.png", "002-sample-b.png"]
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
        file_names(dir.path()),
        ["000-sample-a.png", "001-sample-new.png", "002-sample-b.png"]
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
        file_names(dir.path()),
        ["000-sample-a.png", "001-sample-b.png", "002-sample-0.png"]
    );
}
