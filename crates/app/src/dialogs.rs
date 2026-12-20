use std::{future::Future, path::PathBuf, pin::Pin, rc::Rc};

type Answer = Pin<Box<dyn Future<Output = Option<PathBuf>>>>;

/// The questions the app asks the user through dialogs.
#[derive(Clone)]
pub struct Dialogs(Rc<Questions>);

struct Questions {
    pick_folder: Box<dyn Fn() -> Answer>,
    save_pdf: Box<dyn Fn() -> Answer>,
    pick_numbered_dir: Box<dyn Fn() -> Answer>,
}

impl PartialEq for Dialogs {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Dialogs {
    /// Creates dialogs from three functions.
    ///
    /// `pick_folder` answers the folder to open. `save_pdf` answers the PDF file to export to.
    /// `pick_numbered_dir` answers the folder to export numbered images to. Each answers `None`
    /// when the user cancels.
    pub fn new<F, P, N>(
        pick_folder: impl Fn() -> F + 'static,
        save_pdf: impl Fn() -> P + 'static,
        pick_numbered_dir: impl Fn() -> N + 'static,
    ) -> Self
    where
        F: Future<Output = Option<PathBuf>> + 'static,
        P: Future<Output = Option<PathBuf>> + 'static,
        N: Future<Output = Option<PathBuf>> + 'static,
    {
        Self(Rc::new(Questions {
            pick_folder: Box::new(move || Box::pin(pick_folder())),
            save_pdf: Box::new(move || Box::pin(save_pdf())),
            pick_numbered_dir: Box::new(move || Box::pin(pick_numbered_dir())),
        }))
    }

    pub(crate) fn pick_folder(&self) -> Answer {
        (self.0.pick_folder)()
    }

    pub(crate) fn save_pdf(&self) -> Answer {
        (self.0.save_pdf)()
    }

    pub(crate) fn pick_numbered_dir(&self) -> Answer {
        (self.0.pick_numbered_dir)()
    }
}
