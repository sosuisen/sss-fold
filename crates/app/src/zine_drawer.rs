use std::{path::Path, rc::Rc};

type Draw = dyn Fn(&Path) -> Result<Vec<u8>, String>;

/// The functions that draw a `.zine` file for the exports: as a PNG and as a PDF.
#[derive(Clone)]
pub struct ZineDrawer(Rc<Draws>);

struct Draws {
    png: Box<Draw>,
    pdf: Box<Draw>,
}

impl PartialEq for ZineDrawer {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl ZineDrawer {
    /// Creates a drawer from two functions that take the path of a `.zine` file.
    ///
    /// `png` returns the PNG bytes of the picture, for the numbered export. `pdf` returns the
    /// bytes of a PDF with the sheet as its page, for the PDF export. Each returns a message
    /// when it cannot draw.
    pub fn new(
        png: impl Fn(&Path) -> Result<Vec<u8>, String> + 'static,
        pdf: impl Fn(&Path) -> Result<Vec<u8>, String> + 'static,
    ) -> Self {
        Self(Rc::new(Draws {
            png: Box::new(png),
            pdf: Box::new(pdf),
        }))
    }

    /// Creates the drawer that draws with sss-zine.
    ///
    /// The PNG has the pixel size of the sheet. The PDF has one page with the paper size of the
    /// sheet. Its text stays text and its drawings stay vectors.
    pub fn sss_zine() -> Self {
        Self::new(
            |path| {
                sss_zine_render::render_png(path, 1.)
                    .map(sss_zine_render::Rendered::into_png)
                    .map_err(|error| error.to_string())
            },
            |path| {
                sss_zine_render::render_pdf(path)
                    .map(sss_zine_render::RenderedPdf::into_pdf)
                    .map_err(|error| error.to_string())
            },
        )
    }

    pub(crate) fn draw_png(&self, path: &Path) -> Result<Vec<u8>, String> {
        (self.0.png)(path)
    }

    pub(crate) fn draw_pdf(&self, path: &Path) -> Result<Vec<u8>, String> {
        (self.0.pdf)(path)
    }
}
