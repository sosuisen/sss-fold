use std::{cell::Cell, rc::Rc};

use freya::prelude::*;

use crate::{AppExit, Browser};

const FILE_MENU: &str = "ファイル";
const ABOUT_ITEM: &str = "このアプリについて";
const QUIT_ITEM: &str = "終了";
const APP_URL: &str = "https://github.com/sosuisen/sss-fold/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";
const ICON_PNG: &[u8] = include_bytes!("../../../images/icon.png");
const ICON_SIZE: f32 = 48.;
const LINK_COLOR: (u8, u8, u8) = (0, 102, 204);

const BAR_BACKGROUND: (u8, u8, u8) = (40, 40, 40);
const BAR_TEXT: (u8, u8, u8) = (255, 255, 255);
const BAR_HOVER: (u8, u8, u8) = (70, 70, 70);

#[derive(PartialEq)]
pub(crate) struct MenuBar {
    pub(crate) exit: AppExit,
    pub(crate) browser: Browser,
}

impl Component for MenuBar {
    fn render(&self) -> impl IntoElement {
        let mut is_open = use_state(|| false);
        let about = use_state(|| false);
        let inside = use_hook(PressedInside::default);
        let exit = self.exit.clone();

        rect()
            .width(Size::fill())
            .horizontal()
            .padding((2., 8.))
            .background(BAR_BACKGROUND)
            .color(BAR_TEXT)
            .on_global_pointer_down({
                let inside = inside.clone();
                move |_| {
                    if !inside.take() {
                        is_open.set(false);
                    }
                }
            })
            .child(
                rect()
                    .on_mouse_down({
                        let inside = inside.clone();
                        move |_| inside.mark()
                    })
                    .child(
                        Button::new()
                            .flat()
                            .theme_colors(
                                ButtonColorsThemePartial::default()
                                    .color(BAR_TEXT)
                                    .hover_background(BAR_HOVER),
                            )
                            .on_press(move |_| is_open.toggle())
                            .child(FILE_MENU),
                    )
                    .maybe_child(
                        (*is_open.read()).then(|| items(is_open, about, inside, exit.clone())),
                    ),
            )
            .child(AboutDialog {
                shown: about,
                browser: self.browser.clone(),
            })
    }
}

fn items(
    mut is_open: State<bool>,
    mut about: State<bool>,
    inside: PressedInside,
    exit: AppExit,
) -> Rect {
    rect().width(Size::px(0.)).height(Size::px(0.)).child(
        rect().width(Size::window_percent(100.)).child(
            rect().on_mouse_down(move |_| inside.mark()).child(
                Menu::new()
                    .on_escape(move |()| is_open.set(false))
                    .child(
                        MenuItem::new()
                            .on_press(move |_| {
                                is_open.set(false);
                                about.set(true);
                            })
                            .child(ABOUT_ITEM),
                    )
                    .child(
                        MenuItem::new()
                            .on_press(move |_| {
                                is_open.set(false);
                                exit.exit();
                            })
                            .child(QUIT_ITEM),
                    ),
            ),
        ),
    )
}

#[derive(Clone, Default)]
struct PressedInside(Rc<Cell<bool>>);

impl PressedInside {
    fn mark(&self) {
        self.0.set(true);
    }

    fn take(&self) -> bool {
        self.0.replace(false)
    }
}

#[derive(PartialEq)]
struct AboutDialog {
    shown: State<bool>,
    browser: Browser,
}

impl Component for AboutDialog {
    fn render(&self) -> impl IntoElement {
        let mut shown = self.shown;
        let browser = self.browser.clone();

        Popup::new()
            .width(Size::px(360.))
            .on_close_request(move |()| shown.set(false))
            .maybe(shown(), |el| {
                el.child(
                    PopupContent::new().child(
                        rect()
                            .horizontal()
                            .spacing(16.)
                            .child(
                                ImageViewer::new(("app-icon", ICON_PNG))
                                    .width(Size::px(ICON_SIZE))
                                    .height(Size::px(ICON_SIZE)),
                            )
                            .child(
                                rect()
                                    .spacing(6.)
                                    .child(
                                        label()
                                            .text(format!(
                                                "sss-fold ver.{}",
                                                env!("CARGO_PKG_VERSION")
                                            ))
                                            .font_size(16.),
                                    )
                                    .child(link(APP_URL, browser))
                                    .child(COPYRIGHT),
                            ),
                    ),
                )
                .child(
                    PopupButtons::new().child(
                        Button::new()
                            .on_press(move |_| shown.set(false))
                            .child("OK"),
                    ),
                )
            })
    }
}

fn link(url: &'static str, browser: Browser) -> Rect {
    rect()
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| browser.open(url))
        .child(
            label()
                .text(url)
                .color(LINK_COLOR)
                .text_decoration(TextDecoration::Underline),
        )
}
