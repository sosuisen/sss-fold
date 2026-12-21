use freya::prelude::*;

const FILE_MENU: &str = "ファイル";
const ABOUT_ITEM: &str = "このアプリについて";
const QUIT_ITEM: &str = "終了";
pub(crate) const MENU_BAR_HEIGHT: f32 = 28.;

#[derive(PartialEq)]
pub(crate) struct MenuBar;

impl Component for MenuBar {
    fn render(&self) -> impl IntoElement {
        let mut open = use_state(|| false);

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
                                        .child(MenuButton::new().child(ABOUT_ITEM))
                                        .child(MenuButton::new().child(QUIT_ITEM)),
                                ),
                        )
                    }),
            )
    }
}
