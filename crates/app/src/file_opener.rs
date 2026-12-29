use std::{path::Path, rc::Rc};

use freya::prelude::Platform;

/// What opens the file of a page when the user double-clicks the page.
#[derive(Clone)]
pub struct FileOpener(Rc<dyn Fn(&Path)>);

impl PartialEq for FileOpener {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl FileOpener {
    /// Creates an opener that calls `open` with the path of the file.
    pub fn new(open: impl Fn(&Path) + 'static) -> Self {
        Self(Rc::new(open))
    }

    /// Creates an opener that opens the file in the app that the OS has for it.
    #[must_use]
    pub fn platform() -> Self {
        Self::new(|path| Platform::get().open_url(path.to_string_lossy()))
    }

    pub(crate) fn open(&self, path: &Path) {
        (self.0)(path);
    }
}
