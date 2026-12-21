use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px, rgb,
};

use crate::components::project_info::{ProjectInfo, project_card};
use crate::components::stat_card::stat_card;
use crate::components::status_bar::status_bar;
use crate::components::{header::header, sidebar::sidebar};
use crate::themes::colors::APP_BG;

pub struct App {
    projects: Vec<ProjectInfo>,
}

impl App {
    pub fn new() -> Self {
        let projects: Vec<ProjectInfo> = (0..20).map(|_| ProjectInfo::random()).collect();
        Self { projects }
    }
}

impl Render for App {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_row()
            .overflow_hidden()
            .bg(rgb(APP_BG))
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
                            .child(
                                div()
                                    .flex_none()
                                    .grid()
                                    .grid_cols(2)
                                    .gap_3()
                                    .children(self.projects.iter().map(project_card)),
                            ),
                    )
                    .child(status_bar()),
            )
    }
}
