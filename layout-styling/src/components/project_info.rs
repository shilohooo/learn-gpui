use crate::components::skill_tag::skill_tag;
use fake::Fake;
use fake::faker::job::zh_cn::Title;
use fake::faker::lorem::zh_cn::Sentence;
use fake::faker::name::zh_cn::Name;
use gpui_kit::*;

/// 项目信息
pub struct ProjectInfo {
    /// 项目名称
    pub name: SharedString,
    /// 技术栈
    pub stacks: Vec<SharedString>,
    /// 项目描述
    pub desc: SharedString,
}

impl ProjectInfo {
    pub fn random() -> Self {
        let stacks: Vec<SharedString> = (0..=15).map(|_| Title().fake::<String>().into()).collect();
        let desc: String = Sentence(3..6).fake();

        Self {
            name: Name().fake::<String>().into(),
            stacks,
            desc: desc.into(),
        }
    }
}

/// 项目信息展示卡片
pub fn project_card(project_info: &ProjectInfo) -> impl IntoElement {
    div()
        .w_full()
        .flex_none()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded_lg()
        .bg(rgb(0xFFFFFF))
        .border_1()
        .border_color(rgb(0xE2E8F0))
        .child(
            div()
                .text_xl()
                .text_color(rgb(0x0F172A))
                .child(project_info.name.clone()),
        )
        .child(
            div()
                .flex()
                // 自动换行
                .flex_wrap()
                .gap_2()
                // 遍历渲染多个子元素
                .children(project_info.stacks.iter().cloned().map(skill_tag)),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(0x64748B))
                .child(project_info.desc.clone()),
        )
}
