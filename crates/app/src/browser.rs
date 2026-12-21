use std::rc::Rc;

use freya::prelude::Platform;

/// What opens a URL when the user presses a link.
#[derive(Clone)]
pub struct Browser(Rc<dyn Fn(&str)>);

impl PartialEq for Browser {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Browser {
    /// Creates a browser that calls `open` with the URL.
    pub fn new(open: impl Fn(&str) + 'static) -> Self {
        Self(Rc::new(open))
    }

    /// Creates a browser that opens the URL in the default browser of the OS.
    #[must_use]
    pub fn platform() -> Self {
        Self::new(|url| Platform::get().open_url(url))
    }

    pub(crate) fn open(&self, url: &str) {
        (self.0)(url);
    }
}
