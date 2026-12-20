use std::{path::Path, rc::Rc};

type Draw = dyn Fn(&Path) -> Result<Vec<u8>, String>;

/// The function that draws a `.zine` file as PNG bytes for the exports.
#[derive(Clone)]
pub struct ZineDrawer(Rc<Draw>);

impl PartialEq for ZineDrawer {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl ZineDrawer {
    /// Creates a drawer from a function that takes the path of a `.zine` file.
    ///
    /// The function answers the PNG bytes of the picture, or a message when it cannot draw.
    pub fn new(draw: impl Fn(&Path) -> Result<Vec<u8>, String> + 'static) -> Self {
        Self(Rc::new(draw))
    }

    pub(crate) fn draw(&self, path: &Path) -> Result<Vec<u8>, String> {
        (self.0)(path)
    }
}
