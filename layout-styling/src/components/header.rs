use gpui_kit::*;

pub fn header() -> impl IntoElement {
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
        .border_color(rgb(0xE2E8F0))
        .child(div().text_xl().text_color(rgb(0x0F172A)).child("Projects"))
        .child(
            div()
                .id("add-projects-btn")
                .px_4()
                .py_2()
                .rounded_md()
                .bg(rgb(0x2563EB))
                .text_color(white())
                .cursor_pointer()
                .hover(|this| this.bg(rgb(0x2563EB).alpha(0.6)))
                .child("+ New Projects"),
        )
}
