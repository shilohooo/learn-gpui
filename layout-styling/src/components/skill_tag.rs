use crate::themes::colors::{SKILL_TAG_BG, SKILL_TAG_COLOR};
use gpui_kit::*;

/// 技能标签组件
pub fn skill_tag(skill: impl Into<String>) -> impl IntoElement {
    div()
        .px_3()
        .py_1()
        .rounded_md()
        .bg(rgb(SKILL_TAG_BG))
        .text_color(rgb(SKILL_TAG_COLOR))
        .text_sm()
        .child(skill.into())
}
