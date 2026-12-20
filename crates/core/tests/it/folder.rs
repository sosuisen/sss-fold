use std::{fs, path::Path};

use sss_fold_core::Folder;
use tempfile::TempDir;

fn write_png(dir: &Path, name: &str) {
    image::RgbImage::new(2, 3).save(dir.join(name)).unwrap();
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

// フォルダーを開くと、PNGだけが辞書順のページになり、ファイル名に000-からの連番が付く。
#[test]
fn opening_a_folder_numbers_its_png_files_in_dictionary_order() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-a.png");
    fs::write(dir.path().join("note.txt"), "text").unwrap();

    let folder = Folder::open(dir.path()).unwrap();

    assert_eq!(
        page_names(&folder),
        ["000-sample-a.png", "001-sample-b.png"]
    );
    assert_eq!(
        file_names(dir.path()),
        ["000-sample-a.png", "001-sample-b.png", "note.txt"]
    );
}

// すでに連番の付いたフォルダーを開いても、連番が二重に付かない。
#[test]
fn opening_a_numbered_folder_keeps_single_prefixes() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    Folder::open(dir.path()).unwrap();

    let folder = Folder::open(dir.path()).unwrap();

    assert_eq!(
        page_names(&folder),
        ["000-sample-a.png", "001-sample-b.png"]
    );
    assert_eq!(
        file_names(dir.path()),
        ["000-sample-a.png", "001-sample-b.png"]
    );
}

// ページを別のページ間へ移すと、順序とファイル名の連番が変わる。
#[test]
fn moving_a_page_changes_the_order_and_the_number_prefixes() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let last = folder.pages()[2].id();

    folder.move_page(last, 0).unwrap();

    let expected = ["000-sample-c.png", "001-sample-a.png", "002-sample-b.png"];
    assert_eq!(page_names(&folder), expected);
    assert_eq!(file_names(dir.path()), expected);
    assert_eq!(folder.pages()[0].id(), last);
}

// 外部のPNGをページ間へ取り込むと、フォルダーへコピーされ、その位置のページになる。
#[test]
fn importing_an_outside_png_copies_it_into_the_gap() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    let outside = TempDir::new().unwrap();
    write_png(outside.path(), "sample-new.png");
    fs::write(outside.path().join("note.txt"), "text").unwrap();
    let mut folder = Folder::open(dir.path()).unwrap();

    folder
        .import(
            &[
                outside.path().join("sample-new.png"),
                outside.path().join("note.txt"),
            ],
            1,
        )
        .unwrap();

    let expected = ["000-sample-a.png", "001-sample-new.png", "002-sample-b.png"];
    assert_eq!(page_names(&folder), expected);
    assert_eq!(file_names(dir.path()), expected);
    assert_eq!(file_names(outside.path()), ["note.txt", "sample-new.png"]);
}

// フォルダーに増えたPNGは、同期すると末尾のページになる。
#[test]
fn syncing_appends_png_files_added_to_the_folder() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    write_png(dir.path(), "sample-d.png");
    write_png(dir.path(), "sample-a.png");

    folder.sync().unwrap();

    let expected = [
        "000-sample-b.png",
        "001-sample-c.png",
        "002-sample-a.png",
        "003-sample-d.png",
    ];
    assert_eq!(page_names(&folder), expected);
    assert_eq!(file_names(dir.path()), expected);
}

// フォルダーから消えたPNGは、同期するとページから外れ、連番が詰まる。
#[test]
fn syncing_drops_pages_whose_files_are_gone() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    fs::remove_file(dir.path().join("000-sample-a.png")).unwrap();

    folder.sync().unwrap();

    assert_eq!(page_names(&folder), ["000-sample-b.png"]);
    assert_eq!(file_names(dir.path()), ["000-sample-b.png"]);
}
