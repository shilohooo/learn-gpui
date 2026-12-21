use crate::themes::colors::{HEADER_BG, HEADER_TITLE_COLOR, NEW_PROJECTS_BTN_BG};
use gpui_kit::*;

pub fn header() -> impl IntoElement {
    let new_projects_btn_bg = rgb(NEW_PROJECTS_BTN_BG);
    div()
        .w_full()
        .h(px(64.))
        .flex_none()
        .flex()
        .justify_between()
        .items_center()
        .bg(white())
        .px_6()
        .border_b_1()
        .border_color(rgb(HEADER_BG))
        .child(
            div()
                .text_xl()
                .text_color(rgb(HEADER_TITLE_COLOR))
                .child("Projects"),
        )
        .child(
            div()
                .id("new-projects-btn")
                .px_4()
                .py_2()
                .rounded_md()
                .bg(new_projects_btn_bg)
                .text_color(white())
                .cursor_pointer()
                .hover(|this| this.bg(new_projects_btn_bg.alpha(0.6)))
                .child("+ New Projects"),
        )
}
