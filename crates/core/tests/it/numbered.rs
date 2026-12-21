use std::{fs, path::Path};

use sss_fold_core::{Folder, export_numbered};
use tempfile::TempDir;

fn no_zine(_: &Path) -> Result<Vec<u8>, String> {
    unreachable!("the folder has no zine page")
}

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

// 連番で書き出すと、選んだフォルダーに、ページ順の000-からの番号を付けた画像のコピーができる。
#[test]
fn exporting_numbered_copies_the_images_with_number_prefixes_in_page_order() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let last = folder.pages()[2].id();
    folder.move_page(last, 0).unwrap();
    let out = TempDir::new().unwrap();

    export_numbered(&folder, out.path(), &no_zine).unwrap();

    assert_eq!(
        file_names(out.path()),
        ["000-sample-c.png", "001-sample-a.png", "002-sample-b.png"]
    );
    assert_eq!(
        fs::read(out.path().join("000-sample-c.png")).unwrap(),
        fs::read(dir.path().join("sample-c.png")).unwrap()
    );
    assert_eq!(
        file_names(dir.path()),
        [
            "sample-a.png",
            "sample-b.png",
            "sample-c.png",
            "sss-fold.json"
        ]
    );
}

// 連番で書き出すと、PNG以外の画像のページは、拡張子を変えずにそのままコピーされる。
#[test]
fn exporting_numbered_copies_a_page_that_is_not_a_png_as_it_is_with_its_extension() {
    let dir = TempDir::new().unwrap();
    image::RgbImage::new(2, 3)
        .save(dir.path().join("sample.jpg"))
        .unwrap();
    let folder = Folder::open(dir.path()).unwrap();
    let out = TempDir::new().unwrap();

    export_numbered(&folder, out.path(), &no_zine).unwrap();

    assert_eq!(file_names(out.path()), ["000-sample.jpg"]);
    assert_eq!(
        fs::read(out.path().join("000-sample.jpg")).unwrap(),
        fs::read(dir.path().join("sample.jpg")).unwrap()
    );
}
