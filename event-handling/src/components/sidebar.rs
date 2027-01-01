use crate::model::Page;
use crate::themes::colors::{
    NAV_ITEM_ACTIVE, NAV_ITEM_HOVER, SIDEBAR, SIDEBAR_ACTIVE, VERSION_COLOR,
};
use gpui_kit::IntoElement;
use gpui_kit::*;

/// 侧边栏导航菜单
fn nav_item(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let bg_color = if active { SIDEBAR_ACTIVE } else { SIDEBAR };

    div()
        .id(id)
        .w_full()
        .px_3()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(bg_color))
        .hover(|style| style.bg(rgba(NAV_ITEM_HOVER)))
        .active(|style| style.bg(rgba(NAV_ITEM_ACTIVE)))
        .text_color(rgb(0xE2E8F0))
        .on_click(on_click)
        .child(label)
}

/// 侧边栏组件
pub fn sidebar(
    current_page: Page,
    on_overview: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_projects: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_settings: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .w(px(220.))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .p_4()
        .gap_6()
        .bg(rgb(SIDEBAR))
        .text_color(white())
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::BOLD)
                .child("Workspace"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(nav_item(
                    "nav-overview",
                    "Overview",
                    current_page == Page::Overview,
                    on_overview,
                ))
                .child(nav_item(
                    "nav-projects",
                    "Projects",
                    current_page == Page::Projects,
                    on_projects,
                ))
                .child(nav_item(
                    "nav-settings",
                    "Settings",
                    current_page == Page::Settings,
                    on_settings,
                )),
        )
        // 占位元素，把下面的版本信息顶到最下面
        .child(div().flex_1())
        .child(
            div()
                .text_xs()
                .text_color(rgb(VERSION_COLOR))
                .child("Powered by GPUI Kit 1.0.0"),
        )
}
