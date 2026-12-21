use freya::prelude::*;

const FILE_MENU: &str = "ファイル";
const ABOUT_ITEM: &str = "このアプリについて";
const QUIT_ITEM: &str = "終了";
pub(crate) const MENU_BAR_HEIGHT: f32 = 28.;
const APP_URL: &str = "https://github.com/sosuisen/sss-fold/";
const COPYRIGHT: &str = "(c) Hidekazu Kubota";
const ICON_PNG: &[u8] = include_bytes!("../../../images/icon.png");
const ICON_SIZE: f32 = 48.;

#[derive(PartialEq)]
pub(crate) struct MenuBar;

impl Component for MenuBar {
    fn render(&self) -> impl IntoElement {
        let mut open = use_state(|| false);
        let mut about = use_state(|| false);

        rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::px(MENU_BAR_HEIGHT))
            .padding((0., 4.))
            .cross_align(Alignment::Center)
            .background((235, 235, 235))
            .child(
                rect()
                    .child(
                        Button::new()
                            .flat()
                            .on_press(move |_| open.toggle())
                            .child(FILE_MENU),
                    )
                    .maybe(open(), |el| {
                        el.child(
                            rect()
                                .position(Position::new_absolute().top(MENU_BAR_HEIGHT - 4.))
                                .child(
                                    Menu::new()
                                        .on_close(move |()| open.set(false))
                                        .child(
                                            MenuButton::new()
                                                .on_press(move |_| {
                                                    open.set(false);
                                                    about.set(true);
                                                })
                                                .child(ABOUT_ITEM),
                                        )
                                        .child(MenuButton::new().child(QUIT_ITEM)),
                                ),
                        )
                    }),
            )
            .child(AboutDialog { shown: about })
    }
}

#[derive(PartialEq)]
struct AboutDialog {
    shown: State<bool>,
}

impl Component for AboutDialog {
    fn render(&self) -> impl IntoElement {
        let mut shown = self.shown;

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
                                    .child(APP_URL)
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
