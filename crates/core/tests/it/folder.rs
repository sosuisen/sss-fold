use std::{fs, io, path::Path};

use sss_fold_core::Folder;
use tempfile::TempDir;

fn write_png(dir: &Path, name: &str) {
    image::RgbImage::new(2, 3).save(dir.join(name)).unwrap();
}

fn page_names(folder: &Folder) -> Vec<&str> {
    folder.pages().iter().map(|page| page.file_name()).collect()
}

fn png_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".png"))
        .collect();
    names.sort();
    names
}

// フォルダーを開くと、PNGだけが辞書順のページになり、ファイル名は変わらない。
#[test]
fn opening_a_folder_lists_its_png_files_in_dictionary_order_without_renaming() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-a.png");
    fs::write(dir.path().join("note.txt"), "text").unwrap();

    let folder = Folder::open(dir.path()).unwrap();

    assert_eq!(page_names(&folder), ["sample-a.png", "sample-b.png"]);
    assert_eq!(png_names(dir.path()), ["sample-a.png", "sample-b.png"]);
}

// ページを別のページ間へ移すと、順序は変わり、ファイル名は変わらない。
#[test]
fn moving_a_page_changes_the_order_without_renaming() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let last = folder.pages()[2].id();

    folder.move_page(last, 0).unwrap();

    assert_eq!(
        page_names(&folder),
        ["sample-c.png", "sample-a.png", "sample-b.png"]
    );
    assert_eq!(folder.pages()[0].id(), last);
    assert_eq!(
        png_names(dir.path()),
        ["sample-a.png", "sample-b.png", "sample-c.png"]
    );
}

// フォルダーを開き直すと、前に並べた順序に戻る。
#[test]
fn reopening_a_folder_restores_the_saved_order() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let last = folder.pages()[2].id();
    folder.move_page(last, 1).unwrap();

    let reopened = Folder::open(dir.path()).unwrap();

    assert_eq!(
        page_names(&reopened),
        ["sample-a.png", "sample-c.png", "sample-b.png"]
    );
}

// 外部のPNGをページ間へ取り込むと、元の名前でフォルダーへコピーされ、その位置のページになる。
#[test]
fn importing_an_outside_png_copies_it_into_the_gap_under_its_own_name() {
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

    assert_eq!(
        page_names(&folder),
        ["sample-a.png", "sample-new.png", "sample-b.png"]
    );
    assert_eq!(
        png_names(dir.path()),
        ["sample-a.png", "sample-b.png", "sample-new.png"]
    );
    assert_eq!(png_names(outside.path()), ["sample-new.png"]);
}

// 同じ名前のPNGがフォルダーにあるときは、番号を足した別名でコピーされ、元のファイルは変わらない。
#[test]
fn importing_a_png_with_a_taken_name_copies_it_under_a_numbered_name() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let original = fs::read(dir.path().join("sample-a.png")).unwrap();
    let outside = TempDir::new().unwrap();
    image::RgbImage::new(5, 5)
        .save(outside.path().join("sample-a.png"))
        .unwrap();
    let source = outside.path().join("sample-a.png");
    let mut folder = Folder::open(dir.path()).unwrap();

    folder.import(&[source.clone(), source], 0).unwrap();

    assert_eq!(
        page_names(&folder),
        ["sample-a-2.png", "sample-a-3.png", "sample-a.png"]
    );
    assert_eq!(fs::read(dir.path().join("sample-a.png")).unwrap(), original);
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

    assert_eq!(
        page_names(&folder),
        [
            "sample-b.png",
            "sample-c.png",
            "sample-a.png",
            "sample-d.png"
        ]
    );
}

// フォルダーから消えたPNGは、同期するとページから外れる。
#[test]
fn syncing_drops_pages_whose_files_are_gone() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    fs::remove_file(dir.path().join("sample-a.png")).unwrap();

    folder.sync().unwrap();

    assert_eq!(page_names(&folder), ["sample-b.png"]);
}

// 先頭のページを2枚目と3枚目の間へ移すと、2枚目のページになる。
#[test]
fn moving_the_first_page_into_a_later_gap_puts_it_before_the_page_at_that_gap() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let first = folder.pages()[0].id();

    folder.move_page(first, 2).unwrap();

    assert_eq!(
        page_names(&folder),
        ["sample-b.png", "sample-a.png", "sample-c.png"]
    );
}

// ページを自分のすぐ左の隙間へ移しても、順序は変わらない。
#[test]
fn moving_a_page_into_the_gap_at_its_own_left_keeps_the_order() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    write_png(dir.path(), "sample-c.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let second = folder.pages()[1].id();

    folder.move_page(second, 1).unwrap();

    assert_eq!(
        page_names(&folder),
        ["sample-a.png", "sample-b.png", "sample-c.png"]
    );
}

// JPEG（.jpgと.jpeg）、BMP、GIF、WebPも、ページになる。拡張子の大文字と小文字は区別されない。
#[test]
fn opening_a_folder_lists_its_jpeg_bmp_gif_and_webp_files_as_pages() {
    let names = [
        "sample-a.jpg",
        "sample-b.jpeg",
        "sample-c.JPG",
        "sample-d.bmp",
        "sample-e.gif",
        "sample-f.webp",
    ];
    let dir = TempDir::new().unwrap();
    for name in names {
        fs::write(dir.path().join(name), "").unwrap();
    }

    let folder = Folder::open(dir.path()).unwrap();

    assert_eq!(page_names(&folder), names);
}

// ページの名前を変えると、フォルダーのファイルの名前が変わる。拡張子とページの位置は変わらず、変えた名前が順序に保存される。
#[test]
fn renaming_a_page_renames_its_file_and_keeps_the_extension_and_the_place() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    write_png(dir.path(), "sample-b.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let first = folder.pages()[0].id();

    folder.rename_page(first, "sample-z").unwrap();

    assert_eq!(page_names(&folder), ["sample-z.png", "sample-b.png"]);
    assert_eq!(folder.pages()[0].id(), first);
    assert_eq!(png_names(dir.path()), ["sample-b.png", "sample-z.png"]);
    let reopened = Folder::open(dir.path()).unwrap();
    assert_eq!(page_names(&reopened), ["sample-z.png", "sample-b.png"]);
}

// 同じ名前のファイルがフォルダーにあるときは、名前を変えられず、どのファイルもページも変わらない。
#[test]
fn renaming_a_page_to_a_taken_name_fails_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    fs::write(dir.path().join("sample-b.png"), "the other file").unwrap();
    let mut folder = Folder::open(dir.path()).unwrap();
    let first = folder.pages()[0].id();

    let error = folder.rename_page(first, "sample-b").unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(page_names(&folder), ["sample-a.png", "sample-b.png"]);
    assert_eq!(
        fs::read(dir.path().join("sample-b.png")).unwrap(),
        b"the other file"
    );
}

// 空の名前と、ファイル名に使えない文字のある名前には、変えられない。
#[test]
fn renaming_a_page_to_an_empty_name_or_a_name_with_a_forbidden_character_fails() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    fs::create_dir(dir.path().join("sub")).unwrap();
    let mut folder = Folder::open(dir.path()).unwrap();
    let first = folder.pages()[0].id();

    for stem in [
        "", "sub/b", "sub\\b", "b:c", "b*", "b?", "b\"", "b<", "b>", "b|", "b\n",
    ] {
        let error = folder.rename_page(first, stem).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{stem:?}");
    }
    assert_eq!(png_names(dir.path()), ["sample-a.png"]);
}

// 今と同じ名前に変えても、エラーにならず、何も変わらない。
#[test]
fn renaming_a_page_to_the_name_it_has_changes_nothing() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample-a.png");
    let mut folder = Folder::open(dir.path()).unwrap();
    let first = folder.pages()[0].id();

    folder.rename_page(first, "sample-a").unwrap();

    assert_eq!(page_names(&folder), ["sample-a.png"]);
}

// ページの名前の、拡張子を除いた部分が分かる。
#[test]
fn a_page_tells_its_name_without_the_extension() {
    let dir = TempDir::new().unwrap();
    write_png(dir.path(), "sample.v2.png");
    let folder = Folder::open(dir.path()).unwrap();

    assert_eq!(folder.pages()[0].stem(), "sample.v2");
}
