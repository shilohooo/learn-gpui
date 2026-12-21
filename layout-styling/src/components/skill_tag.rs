use gpui_kit::*;

/// 技能标签组件
pub fn skill_tag(skill: impl Into<String>) -> impl IntoElement {
    div()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(rgb(0xDBEAFE))
        .text_color(rgb(0x1D4ED8))
        .text_sm()
        .child(skill.into())
}
