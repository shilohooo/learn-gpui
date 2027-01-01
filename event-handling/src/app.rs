use crate::{
    components::{
        button::{primary_button, secondary_button},
        header::header,
        project_info::project_card,
        sidebar::sidebar,
        stat_card::stat_card,
    },
    model::{Page, ProjectFilter, ProjectInfo, init_projects},
    themes::colors::{self, PRIMARY_ACTIVE},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

/// 项目管理应用根视图。
pub struct DeveloperApp {
    /// 当前导航页面。
    current_page: Page,

    /// 当前项目筛选条件。
    filter: ProjectFilter,

    /// 项目列表。
    projects: Vec<ProjectInfo>,

    /// 下一个项目 ID。
    next_project_id: usize,
}

impl DeveloperApp {
    /// 创建应用初始状态。
    pub fn new() -> Self {
        Self {
            current_page: Page::Projects,
            filter: ProjectFilter::All,
            projects: init_projects(),
            next_project_id: 4,
        }
    }

    /// 切换导航页面。
    fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        self.current_page = page;
        cx.notify();
    }

    /// 切换项目筛选条件。
    fn set_filter(&mut self, filter: ProjectFilter, cx: &mut Context<Self>) {
        self.filter = filter;
        cx.notify();
    }

    /// 新增演示项目。
    fn add_project(&mut self, cx: &mut Context<Self>) {
        let id = self.next_project_id;

        self.next_project_id += 1;

        self.projects.push(ProjectInfo::random(id));

        self.filter = ProjectFilter::All;

        cx.notify();
    }

    /// 删除指定项目。
    fn delete_project(&mut self, id: usize, cx: &mut Context<Self>) {
        self.projects.retain(|project| project.id != id);

        cx.notify();
    }

    /// 切换指定项目的完成状态。
    fn toggle_project(&mut self, id: usize, cx: &mut Context<Self>) {
        if let Some(project) = self.projects.iter_mut().find(|project| project.id == id) {
            project.completed = !project.completed;
            cx.notify();
        }
    }

    /// 重置演示数据。
    fn reset_projects(&mut self, cx: &mut Context<Self>) {
        self.projects = init_projects();
        self.next_project_id = 4;
        self.filter = ProjectFilter::All;

        cx.notify();
    }

    /// 渲染统计区域。
    fn render_statistics(&self) -> impl IntoElement + use<> {
        let total = self.projects.len();

        let completed = self
            .projects
            .iter()
            .filter(|project| project.completed)
            .count();

        let active = total - completed;

        div()
            .flex()
            .flex_none()
            .gap_4()
            .child(stat_card("Total", total))
            .child(stat_card("Active", active))
            .child(stat_card("Completed", completed))
    }

    /// 渲染项目筛选按钮。
    fn render_filters(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let filters = [
            ("filter-all", "All", ProjectFilter::All),
            ("filter-active", "Active", ProjectFilter::Active),
            ("filter-completed", "Completed", ProjectFilter::Completed),
        ];

        div()
            .flex()
            .flex_none()
            .gap_2()
            .children(filters.into_iter().map(|(id, label, filter)| {
                div()
                    .id(id)
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .text_sm()
                    .bg(rgb(if self.filter == filter {
                        colors::PRIMARY
                    } else {
                        0xE2E8F0
                    }))
                    .text_color(rgb(if self.filter == filter {
                        0xFFFFFF
                    } else {
                        colors::TEXT_PRIMARY
                    }))
                    .hover(|style| {
                        style
                            .bg(rgb(colors::PRIMARY_HOVER))
                            .text_color(rgb(0xFFFFFF))
                    })
                    .active(|style| style.bg(rgb(PRIMARY_ACTIVE)).text_color(white()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_filter(filter, cx);
                    }))
                    .child(label)
            }))
    }

    /// 渲染项目列表。
    fn render_projects(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let projects: Vec<_> = self
            .projects
            .iter()
            .filter(|project| self.filter.matches(project))
            .cloned()
            .collect();

        let empty = projects.is_empty();

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.render_statistics())
            .child(self.render_filters(cx))
            .when(empty, |element| {
                element.child(
                    div()
                        .p_8()
                        .text_color(rgb(colors::TEXT_SECONDARY))
                        .child("No projects found"),
                )
            })
            .children(projects.into_iter().map(|project| {
                let id = project.id;

                project_card(
                    project,
                    cx.listener(move |this, _, _, cx| {
                        this.toggle_project(id, cx);
                    }),
                    cx.listener(move |this, _, _, cx| {
                        this.delete_project(id, cx);
                    }),
                )
            }))
    }

    /// 渲染概览页面。
    fn render_overview(&self) -> impl IntoElement + use<> {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.render_statistics())
            .child(
                div()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(colors::SURFACE))
                    .child("Project statistics overview"),
            )
    }

    /// 渲染设置页面。
    fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_4()
            .p_4()
            .rounded_lg()
            .bg(rgb(colors::SURFACE))
            .child("GPUI Kit 1.0.0")
            .child(secondary_button(
                "reset-projects",
                "Reset Demo Data",
                cx.listener(|this, _, _, cx| {
                    this.reset_projects(cx);
                }),
            ))
            .child(primary_button(
                "back-to-projects",
                "Back to Projects",
                cx.listener(|this, _, _, cx| {
                    this.navigate(Page::Projects, cx);
                }),
            ))
    }

    /// 清空所有已完成的项目
    fn clear_completed(&mut self, _: &mut Context<Self>) {
        self.projects = self
            .projects
            .iter()
            .filter(|p| !p.completed)
            .cloned()
            .collect();
    }
}

impl Render for DeveloperApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.current_page {
            Page::Overview => self.render_overview().into_any_element(),
            Page::Projects => self.render_projects(cx).into_any_element(),
            Page::Settings => self.render_settings(cx).into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .overflow_hidden()
            .bg(rgb(colors::BACKGROUND))
            .text_color(rgb(colors::TEXT_PRIMARY))
            .child(sidebar(
                self.current_page,
                cx.listener(|this, _, _, cx| {
                    this.navigate(Page::Overview, cx);
                }),
                cx.listener(|this, _, _, cx| {
                    this.navigate(Page::Projects, cx);
                }),
                cx.listener(|this, _, _, cx| {
                    this.navigate(Page::Settings, cx);
                }),
            ))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(header(
                        self.current_page,
                        cx.listener(|this, _, _, cx| {
                            this.add_project(cx);
                        }),
                        cx.listener(|this, _, _, cx| {
                            this.clear_completed(cx);
                        }),
                    ))
                    .child(
                        div()
                            .id("main-content")
                            .flex_1()
                            .min_h(px(0.0))
                            .overflow_y_scroll()
                            .p_6()
                            .child(content),
                    ),
            )
    }
}
