use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

const ORDER_FILE: &str = "sss-fold.json";
const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "bmp", "gif", "webp"];
const ZINE_EXTENSION: &str = "zine";
const FORBIDDEN_CHARACTERS: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// The identity of a page, which stays the same while the folder is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageId(u64);

/// One page of the imposition, backed by one image file or one `.zine` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    id: PageId,
    file_name: String,
}

impl Page {
    /// Returns the identity of the page.
    pub fn id(&self) -> PageId {
        self.id
    }

    /// Returns the file name of the page.
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    /// Returns the file name of the page without its extension.
    pub fn stem(&self) -> &str {
        split_extension(&self.file_name).0
    }

    /// Returns whether the page is a `.zine` file of sss-zine.
    pub fn is_zine(&self) -> bool {
        has_extension(&self.file_name, ZINE_EXTENSION)
    }
}

#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Order {
    pages: Vec<String>,
}

/// A folder of page files, kept in page order.
///
/// A page file is an image (PNG, JPEG, BMP, GIF or WebP) or a `.zine` file.
///
/// A file is renamed only by [`Folder::rename_page`], never to keep the order. The order is saved in `sss-fold.json` in the folder.
#[derive(Debug)]
pub struct Folder {
    dir: PathBuf,
    pages: Vec<Page>,
    next_id: u64,
}

impl Folder {
    /// Opens a folder with its saved page order.
    ///
    /// Page files that are not in the saved order follow in dictionary order.
    ///
    /// # Errors
    ///
    /// Returns an error when the folder or the saved order cannot be read, or the order cannot
    /// be saved.
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let mut folder = Self {
            dir: dir.into(),
            pages: Vec::new(),
            next_id: 0,
        };
        for name in folder.load_order()?.pages {
            folder.push_page(name);
        }
        folder.sync()?;
        Ok(folder)
    }

    /// Returns the pages in their current order.
    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    /// Returns the folder that holds the pages.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Drops the pages whose files are gone, appends new page files, and saves the order.
    ///
    /// New files are appended in dictionary order.
    ///
    /// # Errors
    ///
    /// Returns an error when the folder cannot be read or the order cannot be saved.
    pub fn sync(&mut self) -> io::Result<()> {
        let mut names = page_file_names(&self.dir)?;
        names.sort();
        self.pages.retain(|page| names.contains(&page.file_name));
        for name in names {
            if !self.has_page(&name) {
                self.push_page(name);
            }
        }
        self.save_order()
    }

    /// Moves a page to the gap before the page at index `gap`, and saves the order.
    ///
    /// A gap past the last page means the end. An unknown page is left alone.
    ///
    /// # Errors
    ///
    /// Returns an error when the order cannot be saved.
    pub fn move_page(&mut self, id: PageId, gap: usize) -> io::Result<()> {
        let Some(from) = self.pages.iter().position(|page| page.id == id) else {
            return Ok(());
        };
        let page = self.pages.remove(from);
        let to = if gap > from { gap - 1 } else { gap };
        self.pages.insert(to.min(self.pages.len()), page);
        self.save_order()
    }

    /// Copies page files into the folder as pages at the gap before the page at index `gap`.
    ///
    /// A gap past the last page means the end. Files that are neither images nor `.zine` are
    /// skipped. A file whose name is taken is copied under a numbered name such as `name-2.png`.
    ///
    /// # Errors
    ///
    /// Returns an error when a file cannot be copied or the order cannot be saved.
    pub fn import(&mut self, sources: &[PathBuf], gap: usize) -> io::Result<()> {
        let mut gap = gap.min(self.pages.len());
        for source in sources {
            let Some(name) = source.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !is_page_file(name) {
                continue;
            }
            let page = self.new_page(self.free_name(name));
            fs::copy(source, self.dir.join(&page.file_name))?;
            self.pages.insert(gap, page);
            gap += 1;
        }
        self.save_order()
    }

    /// Renames the file of a page to `stem` with the extension it has, and saves the order.
    ///
    /// The page keeps its identity and its place. An unknown page is left alone, and so is a page
    /// that has this name already.
    ///
    /// # Errors
    ///
    /// Returns an error of the kind [`io::ErrorKind::InvalidInput`] when `stem` is empty or has a
    /// character that a file name cannot have: a control character or one of `\ / : * ? " < > |`.
    /// Returns an error of the kind [`io::ErrorKind::AlreadyExists`] when the folder has a file
    /// with the new name. Returns an error when the file cannot be renamed or the order cannot be
    /// saved.
    pub fn rename_page(&mut self, id: PageId, stem: &str) -> io::Result<()> {
        let Some(index) = self.pages.iter().position(|page| page.id == id) else {
            return Ok(());
        };
        let old = &self.pages[index].file_name;
        let new = format!("{stem}{}", split_extension(old).1);
        if new == *old {
            return Ok(());
        }
        if stem.is_empty() || stem.contains(is_forbidden) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        if self.dir.join(&new).exists() {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        fs::rename(self.dir.join(old), self.dir.join(&new))?;
        self.pages[index].file_name = new;
        self.save_order()
    }

    fn free_name(&self, name: &str) -> String {
        let (stem, extension) = split_extension(name);
        let mut candidate = name.to_string();
        let mut number = 2;
        while self.dir.join(&candidate).exists() {
            candidate = format!("{stem}-{number}{extension}");
            number += 1;
        }
        candidate
    }

    fn has_page(&self, file_name: &str) -> bool {
        self.pages.iter().any(|page| page.file_name == file_name)
    }

    fn new_page(&mut self, file_name: String) -> Page {
        let id = PageId(self.next_id);
        self.next_id += 1;
        Page { id, file_name }
    }

    fn push_page(&mut self, file_name: String) {
        let page = self.new_page(file_name);
        self.pages.push(page);
    }

    fn load_order(&self) -> io::Result<Order> {
        match fs::read(self.dir.join(ORDER_FILE)) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Order::default()),
            Err(error) => Err(error),
        }
    }

    fn save_order(&self) -> io::Result<()> {
        let order = Order {
            pages: self
                .pages
                .iter()
                .map(|page| page.file_name.clone())
                .collect(),
        };
        if self.load_order().is_ok_and(|saved| saved == order) {
            return Ok(());
        }
        let json = serde_json::to_vec_pretty(&order)?;
        fs::write(self.dir.join(ORDER_FILE), json)
    }
}

fn page_file_names(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let Ok(name) = entry?.file_name().into_string() else {
            continue;
        };
        if is_page_file(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

fn is_forbidden(character: char) -> bool {
    character.is_control() || FORBIDDEN_CHARACTERS.contains(&character)
}

fn split_extension(name: &str) -> (&str, &str) {
    name.split_at(name.rfind('.').unwrap_or(name.len()))
}

fn is_page_file(name: &str) -> bool {
    IMAGE_EXTENSIONS
        .iter()
        .any(|extension| has_extension(name, extension))
        || has_extension(name, ZINE_EXTENSION)
}

fn has_extension(name: &str, extension: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}
