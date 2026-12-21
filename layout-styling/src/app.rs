use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px, rgb,
};

use crate::components::project_info::{ProjectInfo, project_card};
use crate::components::stat_card::stat_card;
use crate::components::status_bar::status_bar;
use crate::components::{header::header, sidebar::sidebar};

pub struct App {}

impl Render for App {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let projects = [
            ProjectInfo {
                name: "GPUI Learning".into(),
                stacks: vec!["Rust".into(), "GPUI".into()],
                desc: "Desktop GUI learning project".into(),
            },
            ProjectInfo {
                name: "Agent Desktop".into(),
                stacks: vec!["Rust".into(), "Tokio".into(), "SQLite".into()],
                desc: "AI Agent desktop application".into(),
            },
            ProjectInfo {
                name: "Search Tool".into(),
                stacks: vec!["Rust".into(), "ripgrep".into()],
                desc: "Fast local file search".into(),
            },
        ];
        div()
            .size_full()
            .flex()
            .flex_row()
            .overflow_hidden()
            .bg(rgb(0xF1F5F9))
            .child(sidebar())
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(header())
                    .child(
                        div()
                            .id("main-content")
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scroll()
                            .p_6()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .gap_4()
                                    .child(stat_card("Total", 6))
                                    .child(stat_card("Active", 3))
                                    .child(stat_card("Completed", 2)),
                            )
                            .children(projects.into_iter().map(project_card)),
                    )
                    .child(status_bar()),
            )
    }
}
