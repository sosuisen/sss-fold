//! Headless tests of the app window.

use std::{fs, path::Path};

use freya_testing::prelude::*;
use tempfile::TempDir;

const FIRST_ROW_Y: f64 = 150.;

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

fn launch(dir: &Path) -> TestingRunner {
    let dir = dir.to_path_buf();
    let (mut runner, ()) = TestingRunner::new(
        move || sss_fold::app(Some(dir.clone())),
        (800., 600.).into(),
        |_| {},
        1.,
    );
    runner.sync_and_update();
    runner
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
