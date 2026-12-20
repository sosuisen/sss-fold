//! The imposition app.

use std::{env, path::PathBuf};

use freya::prelude::*;

fn main() {
    let initial_dir = env::args_os().nth(1).map(PathBuf::from);
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || sss_fold::app(initial_dir.clone()))
                .with_title("sss-fold")
                .with_size(1000., 720.),
        ),
    );
}
