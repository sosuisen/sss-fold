use std::rc::Rc;

use freya::prelude::Platform;

/// What ends the app when the user chooses quit.
#[derive(Clone)]
pub struct AppExit(Rc<dyn Fn()>);

impl PartialEq for AppExit {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl AppExit {
    /// Creates an exit that calls `exit`.
    pub fn new(exit: impl Fn() + 'static) -> Self {
        Self(Rc::new(exit))
    }

    /// Creates an exit that ends the app through the platform.
    #[must_use]
    pub fn platform() -> Self {
        Self::new(|| Platform::get().exit())
    }

    pub(crate) fn exit(&self) {
        (self.0)();
    }
}
