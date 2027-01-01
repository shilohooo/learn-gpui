use crate::components::button::{danger_button, primary_button};
use crate::model::Page;
use crate::themes::colors::{BORDER, HEADER_TITLE_COLOR, NEW_PROJECTS_BTN_BG, SURFACE};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub fn header(
    page: Page,
    on_add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .w_full()
        .h(px(64.))
        .flex_none()
        .flex()
        .justify_between()
        .items_center()
        .px_6()
        .bg(rgb(SURFACE))
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_xl()
                .text_color(rgb(HEADER_TITLE_COLOR))
                .child(page.name()),
        )
        // 按条件渲染
        .when(page == Page::Projects, |element| {
            element.child(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .items_center()
                    .gap_x_3()
                    .child(primary_button("new-project", "+ New Project", on_add))
                    .child(danger_button(
                        "clear-completed-projects",
                        "Clear Completed Projects",
                        on_clear,
                    )),
            )
        })
}
