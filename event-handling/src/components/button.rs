use crate::themes::colors;
use gpui_kit::*;

/// 支持事件回调的无状态按钮组件 - 主要按钮
///
/// # Params
///
/// - id - 元素 ID，有 ID 才能交互
/// - label - 按钮展示的文本
/// - on_click - 按钮点击的时候要调用的函数，函数签名必须符合 gpui on_click 参数要求
pub fn primary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .role(Role::Button)
        .px_4()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(colors::PRIMARY))
        .text_color(white())
        .hover(|style| style.bg(rgb(colors::PRIMARY_HOVER)))
        .active(|style| style.bg(rgb(colors::PRIMARY_ACTIVE)))
        .on_click(on_click)
        .child(label.into())
}

/// 支持事件回调的无状态按钮组件 - 次要按钮
pub fn secondary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .role(Role::Button)
        .px_3()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(0xE2E8F0))
        .text_color(rgb(colors::TEXT_PRIMARY))
        .hover(|style| style.bg(rgb(0xCBD5E1)))
        .active(|style| style.bg(rgb(0x94A3B8)))
        .on_click(on_click)
        .child(label.into())
}

pub fn danger_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .role(Role::Button)
        .px_4()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(colors::DANGER))
        .text_color(white())
        .hover(|style| style.bg(rgba(colors::DANGER_HOVER)))
        .active(|style| style.bg(rgba(colors::DANGER_ACTIVE)))
        .on_click(on_click)
        .child(label.into())
}
