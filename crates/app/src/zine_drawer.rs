use std::{path::Path, rc::Rc};

type Draw = dyn Fn(&Path) -> Result<Drawn, String>;

/// What a function of a [`ZineDrawer`] made from a `.zine` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawn {
    bytes: Vec<u8>,
    missing_fonts: Vec<String>,
}

impl Drawn {
    /// Creates a result from the bytes of the file and the names of the missing fonts.
    ///
    /// A missing font is a font that the `.zine` file names and the machine does not have. Its
    /// text was drawn with another font.
    pub fn new(bytes: Vec<u8>, missing_fonts: Vec<String>) -> Self {
        Self {
            bytes,
            missing_fonts,
        }
    }

    pub(crate) fn into_parts(self) -> (Vec<u8>, Vec<String>) {
        (self.bytes, self.missing_fonts)
    }
}

impl From<Vec<u8>> for Drawn {
    fn from(bytes: Vec<u8>) -> Self {
        Self::new(bytes, Vec::new())
    }
}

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
    /// bytes of a PDF with the sheet as its page, for the PDF export. Both also return the
    /// names of the fonts that were missing. Each returns a message when it cannot draw.
    pub fn new(
        png: impl Fn(&Path) -> Result<Drawn, String> + 'static,
        pdf: impl Fn(&Path) -> Result<Drawn, String> + 'static,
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
                let rendered =
                    sss_zine_render::render_png(path, 1.).map_err(|error| error.to_string())?;
                let missing_fonts = rendered.missing_fonts().to_vec();
                Ok(Drawn::new(rendered.into_png(), missing_fonts))
            },
            |path| {
                let rendered =
                    sss_zine_render::render_pdf(path).map_err(|error| error.to_string())?;
                let missing_fonts = rendered.missing_fonts().to_vec();
                Ok(Drawn::new(rendered.into_pdf(), missing_fonts))
            },
        )
    }

    pub(crate) fn draw_png(&self, path: &Path) -> Result<Drawn, String> {
        (self.0.png)(path)
    }

    pub(crate) fn draw_pdf(&self, path: &Path) -> Result<Drawn, String> {
        (self.0.pdf)(path)
    }
}
