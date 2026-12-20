use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// One page of the imposition, backed by one PNG file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    file_name: String,
}

impl Page {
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
        let mut pages = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let file_name = format!("{index:03}-{}", base_name(name));
            fs::rename(dir.join(name), dir.join(&file_name))?;
            pages.push(Page { file_name });
        }
        Ok(Self { dir, pages })
    }

    /// Returns the pages in their current order.
    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    /// Returns the folder that holds the pages.
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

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
