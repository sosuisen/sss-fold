use std::io;

use freya::prelude::*;
use sss_fold_core::Page;

use crate::{Session, theme::colors};

pub(crate) const RENAME_ITEM: &str = "ファイル名を変更";
const CANCEL: &str = "キャンセル";
const NAME_TAKEN: &str = "同じ名前のファイルがあります";
const NAME_INVALID: &str = "名前が空か、ファイル名に使えない文字があります";

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Renaming {
    page: State<Option<Page>>,
    name: State<String>,
    notice: State<Option<String>>,
}

impl Renaming {
    pub(crate) fn new(
        page: State<Option<Page>>,
        name: State<String>,
        notice: State<Option<String>>,
    ) -> Self {
        Self { page, name, notice }
    }

    pub(crate) fn start(mut self, page: Page) {
        self.name.set(page.stem().to_string());
        self.notice.set(None);
        self.page.set(Some(page));
    }

    fn cancel(mut self) {
        self.page.set(None);
    }

    fn confirm(mut self, session: Session) {
        let Some(id) = self.page.peek().as_ref().map(Page::id) else {
            return;
        };
        let name = self.name.peek().clone();
        match session.try_apply(|folder| folder.rename_page(id, &name)) {
            Ok(()) => self.page.set(None),
            Err(error) => self.notice.set(Some(notice_of(&error))),
        }
    }
}

fn notice_of(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::AlreadyExists => NAME_TAKEN.to_string(),
        io::ErrorKind::InvalidInput => NAME_INVALID.to_string(),
        _ => error.to_string(),
    }
}

#[derive(PartialEq)]
pub(crate) struct RenameDialog {
    pub(crate) session: Session,
    pub(crate) renaming: Renaming,
}

impl Component for RenameDialog {
    fn render(&self) -> impl IntoElement {
        let session = self.session;
        let renaming = self.renaming;
        let extension = renaming
            .page
            .read()
            .as_ref()
            .map(|page| page.file_name()[page.stem().len()..].to_string());

        Popup::new()
            .width(Size::px(360.))
            .on_close_request(move |()| renaming.cancel())
            .map(extension, |el, extension| {
                el.child(PopupTitle::new(RENAME_ITEM.to_string()))
                    .child(PopupContent::new().child(form(session, renaming, extension)))
                    .child(
                        PopupButtons::new()
                            .child(
                                Button::new()
                                    .on_press(move |_| renaming.cancel())
                                    .child(CANCEL),
                            )
                            .child(
                                Button::new()
                                    .on_press(move |_| renaming.confirm(session))
                                    .child("OK"),
                            ),
                    )
            })
    }
}

fn form(session: Session, renaming: Renaming, extension: String) -> impl IntoElement {
    rect()
        .width(Size::fill())
        .spacing(8.)
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .spacing(4.)
                .cross_align(Alignment::Center)
                .child(
                    Input::new(renaming.name)
                        .auto_focus(true)
                        .width(Size::px(240.))
                        .on_submit(move |_| renaming.confirm(session)),
                )
                .child(label().text(extension)),
        )
        .map(renaming.notice.read().clone(), |el, notice| {
            el.child(label().text(notice).font_size(13.).color(colors().error))
        })
}
