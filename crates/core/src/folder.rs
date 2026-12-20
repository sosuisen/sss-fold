use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// The identity of a page, which stays the same when the page is renamed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageId(u64);

/// One page of the imposition, backed by one PNG file.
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

    /// Returns the current file name of the page, with its number prefix.
    pub fn file_name(&self) -> &str {
        &self.file_name
    }
}

/// A folder of PNG files, kept in page order.
#[derive(Debug)]
pub struct Folder {
    dir: PathBuf,
    pages: Vec<Page>,
    next_id: u64,
}

impl Folder {
    /// Opens a folder and numbers its PNG files in dictionary order.
    ///
    /// # Errors
    ///
    /// Returns an error when the folder cannot be read or a file cannot be renamed.
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        let mut names = png_names(&dir)?;
        names.sort();
        let mut folder = Self {
            dir,
            pages: Vec::new(),
            next_id: 0,
        };
        for name in names {
            folder.push_page(name);
        }
        folder.renumber()?;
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

    /// Moves a page to the gap before the page at index `gap`, and renumbers the files.
    ///
    /// A gap past the last page means the end. An unknown page is left alone.
    ///
    /// # Errors
    ///
    /// Returns an error when a file cannot be renamed.
    pub fn move_page(&mut self, id: PageId, gap: usize) -> io::Result<()> {
        let Some(from) = self.pages.iter().position(|page| page.id == id) else {
            return Ok(());
        };
        let page = self.pages.remove(from);
        let to = if gap > from { gap - 1 } else { gap };
        self.pages.insert(to.min(self.pages.len()), page);
        self.renumber()
    }

    fn push_page(&mut self, file_name: String) {
        let id = PageId(self.next_id);
        self.next_id += 1;
        self.pages.push(Page { id, file_name });
    }

    fn renumber(&mut self) -> io::Result<()> {
        let mut renames = Vec::new();
        for (index, page) in self.pages.iter_mut().enumerate() {
            let target = format!("{index:03}-{}", base_name(&page.file_name));
            if target != page.file_name {
                let parked = format!("{PARKED_PREFIX}{}-{target}", page.id.0);
                fs::rename(self.dir.join(&page.file_name), self.dir.join(&parked))?;
                page.file_name.clone_from(&parked);
                renames.push((index, parked, target));
            }
        }
        for (index, parked, target) in renames {
            fs::rename(self.dir.join(&parked), self.dir.join(&target))?;
            self.pages[index].file_name = target;
        }
        Ok(())
    }
}

const PARKED_PREFIX: &str = ".sss-fold-";

fn png_names(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let Ok(name) = entry?.file_name().into_string() else {
            continue;
        };
        if name.to_ascii_lowercase().ends_with(".png") {
            names.push(name);
        }
    }
    Ok(names)
}

fn base_name(name: &str) -> &str {
    let digits = name.bytes().take_while(u8::is_ascii_digit).count();
    match name[digits..].strip_prefix('-') {
        Some(rest) if digits >= 3 => rest,
        _ => name,
    }
}
