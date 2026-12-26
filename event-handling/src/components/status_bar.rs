use gpui_kit::component::gray_200;
use gpui_kit::*;
use jiff::ZonedDateTime;

/// 状态项
fn status_item(status_text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .id("status-item")
        .px_2()
        .text_sm()
        .hover(|this| this.bg(gray_200()))
        .child(status_text.into())
}

/// 状态栏
pub fn status_bar() -> impl IntoElement {
    let now = ZonedDateTime::now().strftime("%F").to_string();
    let week = ZonedDateTime::now().strftime("%A").to_string();
    let time_info = format!("⏰ {} {}", now, week);
    div()
        .w_full()
        .h(px(32.))
        .px_4()
        .py_2()
        .bg(white())
        .flex()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(status_item(time_info)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(status_item("LF"))
                .child(status_item("UTF-8"))
                .child(status_item("🔖 4 Space"))
                .child(status_item("🔓")),
        )
}
