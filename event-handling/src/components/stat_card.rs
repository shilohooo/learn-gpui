use crate::themes::colors::{BORDER, SURFACE, TEXT_PRIMARY, TEXT_SECONDARY};
use gpui_kit::*;

/// 统计卡片组件
///
/// # Params
///
/// - title - `Into<String>` 类型可以接收 `String` 也可以接收字符串字面量
///
/// # Example
///
/// ```rust
/// use crate::components::stat_card::stat_card;
///
/// stat_card("Total Projects", 6);
/// stat_card(String::from("Acitve Projects"), 3);
/// ```
pub fn stat_card(title: impl Into<String>, value: usize) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .text_sm()
                .text_color(rgb(TEXT_SECONDARY))
                .child(title.into()),
        )
        .child(
            div()
                .text_2xl()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT_PRIMARY))
                .child(value.to_string()),
        )
}
