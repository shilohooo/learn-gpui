use crate::themes::colors::{SIDEBAR_BG, VERSION_COLOR};
use gpui_kit::IntoElement;
use gpui_kit::*;

/// 侧边栏导航菜单
///
/// use<> 是精确捕获语法，<> 里面声明要捕获的生命周期，多个使用英文逗号分隔
///
/// 如果为空则表示不捕获任何范型参数或生命周期
///
/// 在该函数中，name 参数类型为 &'str，它有一个隐式生命周期，在 Rust 2024以及之前的版本中，
///
/// 返回值中的 impl Trait 会默认捕获作用域内所有的泛型参数和生命周期，如果不写 use<>，
///
/// 编译器可能会认为函数内部借用了 name 所指向的数据。
///
/// 实际上这里使用 name.to_owned() 获取所有权，不是借用
fn nav_item(name: &str, active: bool) -> impl IntoElement + use<> {
    div()
        .w_full()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(if active { rgb(0x334155) } else { rgb(0x0F172A) })
        .text_color(rgb(0xE2E8F0))
        .child(name.to_owned())
}

pub fn sidebar() -> impl IntoElement {
    div()
        .w(px(220.))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .p_4()
        .gap_6()
        .bg(rgb(SIDEBAR_BG))
        .text_color(white())
        .child(div().text_xl().child("Workspace"))
        .child(
            div().flex().flex_col().gap_2().children(
                ["Overview", "Projects", "Settings"]
                    .into_iter()
                    .enumerate()
                    .map(|(idx, name)| nav_item(name, idx == 1)),
            ),
        )
        // 占位元素，把下面的版本信息顶到最下面
        .child(div().flex_1())
        .child(
            div()
                .text_xs()
                .text_color(rgb(VERSION_COLOR))
                .child("Powered by GPUI Kit 1.0.0:)"),
        )
}
