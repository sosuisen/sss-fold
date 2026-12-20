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
    base_name: String,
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

    fn parked_name(&self) -> String {
        format!(".sss-fold-{}-{}", self.id.0, self.base_name)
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
        let mut folder = Self {
            dir: dir.into(),
            pages: Vec::new(),
            next_id: 0,
        };
        folder.sync()?;
        Ok(folder)
    }

    /// Drops the pages whose files are gone, appends new PNG files, and renumbers.
    ///
    /// New files are appended in dictionary order.
    ///
    /// # Errors
    ///
    /// Returns an error when the folder cannot be read or a file cannot be renamed.
    pub fn sync(&mut self) -> io::Result<()> {
        let mut names = png_names(&self.dir)?;
        names.sort();
        self.pages.retain(|page| names.contains(&page.file_name));
        for name in names {
            if !self.pages.iter().any(|page| page.file_name == name) {
                self.push_page(name);
            }
        }
        self.renumber()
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

    /// Copies PNG files into the folder as pages at the gap before the page at index `gap`.
    ///
    /// A gap past the last page means the end. Files that are not PNG are skipped.
    ///
    /// # Errors
    ///
    /// Returns an error when a file cannot be copied or renamed.
    pub fn import(&mut self, sources: &[PathBuf], gap: usize) -> io::Result<()> {
        let mut gap = gap.min(self.pages.len());
        for source in sources {
            let Some(name) = source.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !is_png(name) {
                continue;
            }
            let mut page = self.new_page(name.to_string());
            page.file_name = page.parked_name();
            fs::copy(source, self.dir.join(&page.file_name))?;
            self.pages.insert(gap, page);
            gap += 1;
        }
        self.renumber()
    }

    fn new_page(&mut self, file_name: String) -> Page {
        let id = PageId(self.next_id);
        self.next_id += 1;
        Page {
            id,
            base_name: base_name(&file_name).to_string(),
            file_name,
        }
    }

    fn push_page(&mut self, file_name: String) {
        let page = self.new_page(file_name);
        self.pages.push(page);
    }

    fn renumber(&mut self) -> io::Result<()> {
        let mut renames = Vec::new();
        for (index, page) in self.pages.iter_mut().enumerate() {
            let target = format!("{index:03}-{}", page.base_name);
            if target != page.file_name {
                let parked = page.parked_name();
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

fn png_names(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let Ok(name) = entry?.file_name().into_string() else {
            continue;
        };
        if is_png(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

fn is_png(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".png")
}

fn base_name(name: &str) -> &str {
    let digits = name.bytes().take_while(u8::is_ascii_digit).count();
    match name[digits..].strip_prefix('-') {
        Some(rest) if digits >= 3 => rest,
        _ => name,
    }
}
