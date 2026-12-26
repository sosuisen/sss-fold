use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use freya::prelude::*;
use sss_fold_core::{ExportError, Folder, Page, PdfExport, export_numbered_page};

use crate::ZineDrawer;

const EXPORTING: &str = "書き出しています…";
const EXPORTED: &str = "できました！";
pub(crate) const EXPORT_PAUSE: Duration = Duration::from_millis(1);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Progress {
    Idle,
    Running { done: usize, total: usize },
    Done,
}

pub(crate) enum ExportJob {
    Pdf { pdf: Box<PdfExport>, out: PathBuf },
    Numbered { out_dir: PathBuf },
}

impl ExportJob {
    pub(crate) fn add(
        &mut self,
        folder: &Folder,
        index: usize,
        page: &Page,
        drawer: &ZineDrawer,
    ) -> Result<(), ExportError> {
        match self {
            Self::Pdf { pdf, .. } => {
                pdf.add_page(folder, page, &|path: &Path| drawer.draw_pdf(path))
            }
            Self::Numbered { out_dir } => {
                let render = |path: &Path| drawer.draw_png(path);
                export_numbered_page(folder, out_dir, index, page, &render)
            }
        }
    }

    pub(crate) fn finish(self) -> Result<String, ExportError> {
        match self {
            Self::Pdf { pdf, out } => {
                pdf.save(&out)?;
                Ok(format!("{} を書き出しました", out.display()))
            }
            Self::Numbered { out_dir } => {
                Ok(format!("{} へ連番で書き出しました", out_dir.display()))
            }
        }
    }
}

#[derive(PartialEq)]
pub(crate) struct ExportDialog {
    pub(crate) progress: State<Progress>,
}

impl Component for ExportDialog {
    fn render(&self) -> impl IntoElement {
        let mut progress = self.progress;
        let shown = match *progress.read() {
            Progress::Idle => None,
            shown => Some(shown),
        };
        let mut close = move || {
            if *progress.peek() == Progress::Done {
                progress.set(Progress::Idle);
            }
        };

        Popup::new()
            .width(Size::px(280.))
            .on_close_request(move |()| close())
            .map(shown, |el, shown| match shown {
                Progress::Running { done, total } => el.child(
                    PopupContent::new().child(
                        rect()
                            .width(Size::fill())
                            .spacing(12.)
                            .child(EXPORTING)
                            .child(ProgressBar::new(percent(done, total)).show_progress(false))
                            .child(format!("{done} / {total}")),
                    ),
                ),
                _ => el.child(PopupContent::new().child(EXPORTED)).child(
                    PopupButtons::new().child(Button::new().on_press(move |_| close()).child("OK")),
                ),
            })
    }
}

fn percent(done: usize, total: usize) -> f32 {
    done as f32 * 100. / total.max(1) as f32
}
