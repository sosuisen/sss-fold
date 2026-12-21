//! The imposition app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{env, path::PathBuf};

use freya::prelude::*;
use sss_fold::{Dialogs, ZineDrawer};

fn main() {
    let initial_dir = env::args_os().nth(1).map(PathBuf::from);
    let dialogs = Dialogs::new(pick_folder, save_pdf, pick_folder);
    let drawer = ZineDrawer::sss_zine();
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || {
                sss_fold::app(initial_dir.clone(), dialogs.clone(), drawer.clone())
            })
            .with_title("sss-fold")
            .with_size(1000., 720.),
        ),
    );
}

async fn pick_folder() -> Option<PathBuf> {
    let folder = rfd::AsyncFileDialog::new().pick_folder().await?;
    Some(folder.path().to_path_buf())
}

async fn save_pdf() -> Option<PathBuf> {
    let file = rfd::AsyncFileDialog::new()
        .add_filter("PDF", &["pdf"])
        .set_file_name("pages.pdf")
        .save_file()
        .await?;
    Some(file.path().to_path_buf())
}
