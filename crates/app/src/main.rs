//! The imposition app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{env, path::PathBuf};

use freya::prelude::*;
#[cfg(not(windows))]
use freya::winit::{event_loop::ActiveEventLoop, window::WindowAttributes};
use sss_fold::{AppExit, Browser, Dialogs, FileOpener, ZineDrawer};
#[cfg(windows)]
use windows_icon::with_icons;

fn main() {
    let initial_dir = env::args_os().nth(1).map(PathBuf::from);
    let dialogs = Dialogs::new(pick_folder, save_pdf, pick_folder);
    let drawer = ZineDrawer::sss_zine();
    let exit = AppExit::platform();
    let browser = Browser::platform();
    let opener = FileOpener::platform();
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(move || {
                sss_fold::app(
                    initial_dir.clone(),
                    dialogs.clone(),
                    drawer.clone(),
                    exit.clone(),
                    browser.clone(),
                    opener.clone(),
                )
            })
            .with_title("sss-fold")
            .with_size(1000., 720.)
            .with_window_attributes(with_icons),
        ),
    );
}

#[cfg(not(windows))]
fn with_icons(attributes: WindowAttributes, _event_loop: &ActiveEventLoop) -> WindowAttributes {
    attributes
}

#[cfg(windows)]
mod windows_icon {
    use freya::winit::{
        dpi::PhysicalSize,
        event_loop::ActiveEventLoop,
        platform::windows::{IconExtWindows, WindowAttributesExtWindows},
        window::{Icon, WindowAttributes},
    };

    const ICON_RESOURCE: u16 = 1;
    const SMALL_ICON_SIZE: f64 = 16.;
    const LARGE_ICON_SIZE: f64 = 32.;

    pub(super) fn with_icons(
        attributes: WindowAttributes,
        event_loop: &ActiveEventLoop,
    ) -> WindowAttributes {
        let scale = event_loop
            .primary_monitor()
            .map_or(1., |monitor| monitor.scale_factor());
        attributes
            .with_window_icon(icon(SMALL_ICON_SIZE * scale))
            .with_taskbar_icon(icon(LARGE_ICON_SIZE * scale))
    }

    fn icon(size: f64) -> Option<Icon> {
        let size = size.round() as u32;
        Icon::from_resource(ICON_RESOURCE, Some(PhysicalSize::new(size, size))).ok()
    }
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
