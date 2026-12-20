use std::{future::Future, path::PathBuf, pin::Pin, rc::Rc};

type Answer = Pin<Box<dyn Future<Output = Option<PathBuf>>>>;

/// The questions the app asks the user through dialogs.
#[derive(Clone)]
pub struct Dialogs {
    pick_folder: Rc<dyn Fn() -> Answer>,
    save_pdf: Rc<dyn Fn() -> Answer>,
}

impl PartialEq for Dialogs {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.pick_folder, &other.pick_folder)
            && Rc::ptr_eq(&self.save_pdf, &other.save_pdf)
    }
}

impl Dialogs {
    /// Creates dialogs from two functions.
    ///
    /// `pick_folder` answers the folder to open. `save_pdf` answers the file to export to.
    /// Each answers `None` when the user cancels.
    pub fn new<F, P>(
        pick_folder: impl Fn() -> F + 'static,
        save_pdf: impl Fn() -> P + 'static,
    ) -> Self
    where
        F: Future<Output = Option<PathBuf>> + 'static,
        P: Future<Output = Option<PathBuf>> + 'static,
    {
        Self {
            pick_folder: Rc::new(move || Box::pin(pick_folder())),
            save_pdf: Rc::new(move || Box::pin(save_pdf())),
        }
    }

    pub(crate) fn pick_folder(&self) -> Answer {
        (self.pick_folder)()
    }

    pub(crate) fn save_pdf(&self) -> Answer {
        (self.save_pdf)()
    }
}
