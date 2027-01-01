use crate::components::skill_tag::skill_tag;
use crate::model::ProjectInfo;
use crate::themes::colors::{
    BORDER, DANGER, DANGER_ACTIVE, PRIMARY, SUCCESS, SURFACE, TEXT_SECONDARY,
};
use gpui_kit::*;

/// 项目信息展示卡片
pub fn project_card(
    project: ProjectInfo,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_delete: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let status = if project.completed {
        "Completed"
    } else {
        "Mark Completed"
    };

    let status_color = if project.completed {
        SUCCESS
    } else {
        TEXT_SECONDARY
    };

    div()
        .id(("project_card", project.id))
        .w_full()
        .flex_none()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded_lg()
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(BORDER))
        .hover(|style| style.border_color(rgb(PRIMARY)))
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .child(project.name),
                )
                .child(
                    div()
                        .id("delete")
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .cursor_pointer()
                        .text_sm()
                        .text_color(rgb(DANGER))
                        .hover(|style| style.bg(rgb(0xFEE2E2)))
                        .active(|style| style.bg(rgba(DANGER_ACTIVE)).text_color(white()))
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            on_delete(event, window, cx);
                        })
                        .child("Delete"),
                ),
        )
        .child(
            div()
                .flex()
                // 自动换行
                .flex_wrap()
                .gap_2()
                // 遍历渲染多个子元素
                .children(project.stacks.iter().cloned().map(skill_tag)),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(TEXT_SECONDARY))
                .child(project.desc.clone()),
        )
        .child(
            div()
                .id("toggle-status")
                .cursor_pointer()
                .text_sm()
                .text_color(rgb(status_color))
                .hover(|style| style.text_color(rgb(PRIMARY)))
                .on_click(on_toggle)
                .child(status),
        )
}
