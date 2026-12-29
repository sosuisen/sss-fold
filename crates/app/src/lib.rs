//! The window of the imposition app.

use std::{collections::BTreeSet, io, path::PathBuf, time::Duration};

use freya::prelude::*;

mod app_exit;
mod browser;
mod dialogs;
mod export;
mod file_opener;
mod menu;
mod rename;
mod theme;
mod zine_drawer;

pub use app_exit::AppExit;
pub use browser::Browser;
use bytes::Bytes;
pub use dialogs::Dialogs;
use export::{EXPORT_PAUSE, ExportDialog, ExportJob, Progress};
pub use file_opener::FileOpener;
use menu::MenuBar;
use rename::{RENAME_ITEM, RenameDialog, Renaming};
use sss_fold_core::{ExportError, Folder, Page, PageId, PdfExport, zine_thumbnail};
use theme::{PLACEHOLDER, WINDOW, app_theme, colors};
pub use zine_drawer::{Drawn, ZineDrawer};

const CELL_WIDTH: f32 = 180.;
const CELL_HEIGHT: f32 = 250.;
const BAR_WIDTH: f32 = 4.;
const LABEL_HEIGHT: f32 = 24.;
const ACCENT: (u8, u8, u8) = (0, 120, 215);
const DROP_HINT: &str = "画像や.zineファイルを含むフォルダーをここへドロップしてください";
#[derive(Clone, Copy, PartialEq)]
struct Session {
    folder: State<Option<Folder>>,
    pages: State<Vec<Page>>,
    status: State<String>,
    progress: State<Progress>,
    missing_fonts: State<Vec<String>>,
}

impl Session {
    fn open(mut self, dir: PathBuf) {
        match Folder::open(dir) {
            Ok(folder) => {
                self.status.set(folder.dir().display().to_string());
                self.pages.set(folder.pages().to_vec());
                self.folder.set(Some(folder));
            }
            Err(error) => self.status.set(error.to_string()),
        }
    }

    fn drop_paths(self, paths: Vec<PathBuf>, gap: usize) {
        match paths.iter().find(|path| path.is_dir()) {
            Some(dir) => self.open(dir.clone()),
            None => self.apply(move |folder| folder.import(&paths, gap)),
        }
    }

    fn apply(mut self, action: impl FnOnce(&mut Folder) -> io::Result<()>) {
        if let Err(error) = self.try_apply(action) {
            self.status.set(error.to_string());
        }
    }

    fn try_apply(mut self, action: impl FnOnce(&mut Folder) -> io::Result<()>) -> io::Result<()> {
        let mut guard = self.folder.write();
        let Some(folder) = guard.as_mut() else {
            return Ok(());
        };
        let result = action(folder);
        self.pages.set_if_modified(folder.pages().to_vec());
        result
    }

    async fn export(mut self, job: ExportJob, drawer: ZineDrawer) {
        let pages = self.pages.peek().clone();
        match self.run(job, &pages, &drawer).await {
            Ok((message, missing_fonts)) => {
                self.status.set(message);
                self.missing_fonts.set(missing_fonts);
                self.progress.set(Progress::Done);
            }
            Err(error) => {
                self.status.set(error.to_string());
                self.progress.set(Progress::Idle);
            }
        }
    }

    async fn run(
        mut self,
        mut job: ExportJob,
        pages: &[Page],
        drawer: &ZineDrawer,
    ) -> Result<(String, Vec<String>), ExportError> {
        let total = pages.len();
        let mut missing_fonts = BTreeSet::new();
        for (index, page) in pages.iter().enumerate() {
            self.progress.set(Progress::Running { done: index, total });
            timer(EXPORT_PAUSE).await;
            if let Some(folder) = self.folder.peek().as_ref() {
                missing_fonts.extend(job.add(folder, index, page, drawer)?);
            }
        }
        self.progress.set(Progress::Running { done: total, total });
        timer(EXPORT_PAUSE).await;
        Ok((job.finish()?, missing_fonts.into_iter().collect()))
    }
}

/// Returns the root element of the app, which opens `initial_dir` at the start when given.
///
/// The buttons ask `dialogs` for the folder to open and the file to export to. The exports draw
/// `.zine` pages with `drawer`. Quit in the file menu calls `exit`. The
/// URL in the about dialog opens in `browser`. A double click on a page opens its file with
/// `opener`.
pub fn app(
    initial_dir: Option<PathBuf>,
    dialogs: Dialogs,
    drawer: ZineDrawer,
    exit: AppExit,
    browser: Browser,
    opener: FileOpener,
) -> impl IntoElement {
    use_init_theme(app_theme);
    let session = Session {
        folder: use_state(|| None),
        pages: use_state(Vec::new),
        status: use_state(String::new),
        progress: use_state(|| Progress::Idle),
        missing_fonts: use_state(Vec::new),
    };
    let hover_gap = use_state(|| None::<usize>);
    let renaming = Renaming::new(
        use_state(|| None),
        use_state(String::new),
        use_state(|| None),
    );
    let mut file_hover = use_state(|| false);

    use_hook(move || {
        if let Some(dir) = initial_dir {
            session.open(dir);
        }
        spawn(async move {
            loop {
                timer(Duration::from_secs(1)).await;
                session.apply(Folder::sync);
            }
        });
    });

    rect()
        .width(Size::fill())
        .height(Size::fill())
        .background(WINDOW)
        .theme_color()
        .on_global_file_hover(move |_| file_hover.set_if_modified(true))
        .on_global_file_hover_cancelled(move |_| file_hover.set_if_modified(false))
        .child(MenuBar { exit, browser })
        .child(Toolbar {
            session,
            dialogs,
            drawer,
        })
        .child(Stage {
            session,
            hover_gap,
            file_hover,
            opener,
            renaming,
        })
        .child(RenameDialog { session, renaming })
        .child(ContextMenuViewer::new())
        .child(ExportDialog {
            progress: session.progress,
            missing_fonts: session.missing_fonts,
        })
}

#[derive(PartialEq)]
struct Toolbar {
    session: Session,
    dialogs: Dialogs,
    drawer: ZineDrawer,
}

impl Component for Toolbar {
    fn render(&self) -> impl IntoElement {
        let session = self.session;
        let open_dialogs = self.dialogs.clone();
        let export_dialogs = self.dialogs.clone();
        let numbered_dialogs = self.dialogs.clone();
        let export_drawer = self.drawer.clone();
        let numbered_drawer = self.drawer.clone();
        let has_pages = !session.pages.read().is_empty();

        rect()
            .horizontal()
            .width(Size::fill())
            .padding(8.)
            .spacing(8.)
            .cross_align(Alignment::Center)
            .child(
                Button::new()
                    .on_press(move |_| {
                        let dialogs = open_dialogs.clone();
                        spawn(async move {
                            if let Some(dir) = dialogs.pick_folder().await {
                                session.open(dir);
                            }
                        });
                    })
                    .child("フォルダーを開く"),
            )
            .child(
                Button::new()
                    .enabled(has_pages)
                    .on_press(move |_| {
                        let dialogs = export_dialogs.clone();
                        let drawer = export_drawer.clone();
                        spawn(async move {
                            if let Some(out) = dialogs.save_pdf().await {
                                let pdf = Box::new(PdfExport::new());
                                session.export(ExportJob::Pdf { pdf, out }, drawer).await;
                            }
                        });
                    })
                    .child("エクスポート"),
            )
            .child(
                Button::new()
                    .enabled(has_pages)
                    .on_press(move |_| {
                        let dialogs = numbered_dialogs.clone();
                        let drawer = numbered_drawer.clone();
                        spawn(async move {
                            if let Some(out_dir) = dialogs.pick_numbered_dir().await {
                                session
                                    .export(ExportJob::Numbered { out_dir }, drawer)
                                    .await;
                            }
                        });
                    })
                    .child("連番でエクスポート"),
            )
            .child(label().text(session.status.read().clone()).font_size(13.))
    }
}

#[derive(PartialEq)]
struct Stage {
    session: Session,
    hover_gap: State<Option<usize>>,
    file_hover: State<bool>,
    opener: FileOpener,
    renaming: Renaming,
}

impl Component for Stage {
    fn render(&self) -> impl IntoElement {
        let session = self.session;
        let hover_gap = self.hover_gap;
        let mut file_hover = self.file_hover;
        let pages = session.pages.read().clone();
        let is_open = session.folder.read().is_some();
        let dir = session
            .folder
            .peek()
            .as_ref()
            .map(|folder| folder.dir().to_path_buf())
            .unwrap_or_default();
        let last_gap = pages.len();
        let opener = self.opener.clone();
        let renaming = self.renaming;

        let cells = pages
            .into_iter()
            .enumerate()
            .map(move |(index, page)| -> Element {
                rect()
                    .key(page.id())
                    .child(PageCell {
                        path: dir.join(page.file_name()),
                        page,
                        index,
                        session,
                        hover_gap,
                        opener: opener.clone(),
                        renaming,
                    })
                    .into()
            });

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .on_file_drop(move |event: Event<FileEventData>| {
                file_hover.set_if_modified(false);
                session.drop_paths(event.file_paths.clone(), last_gap);
            })
            .maybe(*file_hover.read(), |el| {
                el.border(Border::new().fill(ACCENT).width(3.))
            })
            .child(
                DropZone::<PageId>::new(move |id: PageId| {
                    session.apply(move |folder| folder.move_page(id, last_gap));
                })
                .width(Size::fill())
                .height(Size::fill())
                .child(if is_open {
                    page_grid(cells).into_element()
                } else {
                    drop_hint().into_element()
                }),
            )
    }
}

fn page_grid(cells: impl Iterator<Item = Element>) -> impl IntoElement {
    ScrollView::new().child(
        rect()
            .width(Size::fill())
            .horizontal()
            .content(Content::wrap())
            .padding(8.)
            .children(cells),
    )
}

fn drop_hint() -> impl IntoElement {
    rect()
        .width(Size::fill())
        .height(Size::fill())
        .center()
        .child(
            label()
                .text(DROP_HINT)
                .font_size(16.)
                .color(colors().text_secondary),
        )
}

#[derive(PartialEq)]
struct PageCell {
    page: Page,
    path: PathBuf,
    index: usize,
    session: Session,
    hover_gap: State<Option<usize>>,
    opener: FileOpener,
    renaming: Renaming,
}

impl Component for PageCell {
    fn render(&self) -> impl IntoElement {
        let hover_gap = *self.hover_gap.read();
        let name = self.page.file_name().to_string();
        let opener = self.opener.clone();
        let path = self.path.clone();
        let renaming = self.renaming;
        let page = self.page.clone();

        DragZone::new(self.page.id())
            .drag_element(
                rect()
                    .padding(6.)
                    .theme_background()
                    .border(Border::new().fill(ACCENT).width(1.))
                    .child(label().text(name.clone()).font_size(12.)),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::px(CELL_WIDTH))
                    .height(Size::px(CELL_HEIGHT))
                    .on_pointer_down(move |event: Event<PointerEventData>| {
                        if is_secondary(event.data()) {
                            ContextMenu::open_from_down(page_menu(renaming, page.clone()));
                        } else if event.data().is_primary()
                            && EventsCombos::<()>::pressed(event.global_location()).is_double()
                        {
                            opener.open(&path);
                        }
                    })
                    .child(gap_bar(hover_gap == Some(self.index)))
                    .child(
                        rect()
                            .width(Size::px(CELL_WIDTH - BAR_WIDTH * 2.))
                            .height(Size::fill())
                            .padding(6.)
                            .cross_align(Alignment::Center)
                            .child(Thumbnail {
                                path: self.path.clone(),
                                is_zine: self.page.is_zine(),
                            })
                            .child(
                                label()
                                    .text(name)
                                    .font_size(12.)
                                    .max_lines(1)
                                    .height(Size::px(LABEL_HEIGHT)),
                            ),
                    )
                    .child(gap_bar(hover_gap == Some(self.index + 1)))
                    .child(GapZone {
                        gap: self.index,
                        left: 0.,
                        session: self.session,
                        hover_gap: self.hover_gap,
                    })
                    .child(GapZone {
                        gap: self.index + 1,
                        left: CELL_WIDTH / 2.,
                        session: self.session,
                        hover_gap: self.hover_gap,
                    }),
            )
    }
}

fn is_secondary(pointer: &PointerEventData) -> bool {
    matches!(pointer, PointerEventData::Mouse(mouse) if mouse.button == Some(MouseButton::Right))
}

fn page_menu(renaming: Renaming, page: Page) -> Menu {
    Menu::new().child(
        MenuItem::new()
            .on_press(move |_| {
                ContextMenu::close();
                renaming.start(page.clone());
            })
            .child(RENAME_ITEM),
    )
}

#[derive(PartialEq)]
struct Thumbnail {
    path: PathBuf,
    is_zine: bool,
}

impl Component for Thumbnail {
    fn render(&self) -> impl IntoElement {
        let path = self.path.clone();
        let is_zine = self.is_zine;
        let zine_jpeg = use_hook(move || {
            is_zine
                .then(|| zine_thumbnail(&path).ok().flatten())
                .flatten()
                .map(Bytes::from)
        });
        let source = match zine_jpeg {
            Some(jpeg) => Some(ImageSource::from((self.path.clone(), jpeg))),
            None if is_zine => None,
            None => Some(ImageSource::from(self.path.clone())),
        };
        let missing = source.is_none();

        rect()
            .width(Size::fill())
            .height(Size::px(CELL_HEIGHT - LABEL_HEIGHT - 12.))
            .center()
            .map(source, |el, source| {
                el.child(
                    ImageViewer::new(source)
                        .width(Size::fill())
                        .height(Size::fill()),
                )
            })
            .maybe(missing, |el| el.background(PLACEHOLDER).child(".zine"))
    }
}

fn gap_bar(active: bool) -> impl IntoElement {
    rect()
        .width(Size::px(BAR_WIDTH))
        .height(Size::fill())
        .maybe(active, |el| el.background(ACCENT))
}

#[derive(PartialEq)]
struct GapZone {
    gap: usize,
    left: f32,
    session: Session,
    hover_gap: State<Option<usize>>,
}

impl Component for GapZone {
    fn render(&self) -> impl IntoElement {
        let gap = self.gap;
        let session = self.session;
        let mut hover_gap = self.hover_gap;

        DropZone::<PageId>::new(move |id: PageId| {
            session.apply(move |folder| folder.move_page(id, gap));
        })
        .on_drag_over(move |over: bool| {
            if over {
                hover_gap.set_if_modified(Some(gap));
            } else if *hover_gap.peek() == Some(gap) {
                hover_gap.set(None);
            }
        })
        .position(Position::new_absolute().left(self.left).top(0.))
        .width(Size::px(CELL_WIDTH / 2.))
        .height(Size::px(CELL_HEIGHT))
        .child(
            rect()
                .width(Size::fill())
                .height(Size::fill())
                .on_file_drop(move |event: Event<FileEventData>| {
                    event.stop_propagation();
                    session.drop_paths(event.file_paths.clone(), gap);
                }),
        )
    }
}
