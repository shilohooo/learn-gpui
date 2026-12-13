// use gpui::{
//     App, AppContext, Bounds, Context, IntoElement, ParentElement, QuitMode, Render, SharedString,
//     Styled, TaskExt, Window, WindowBounds, WindowOptions, div, px, rgb, size,
// };
// use gpui_platform::application;
//
// struct HelloWorld {
//     text: SharedString,
// }
//
// impl Render for HelloWorld {
//     /// gpui 组件需要实现 Render trait 才能渲染，重写 render 方法
//     /// render 方法决定了这个视图长什么样子，也就是有啥内容
//     /// 组件的写法为链式 builder模式，方法名称参考 web 前端
//     /// 样式参考 tailwindcss
//     fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
//         div()
//             .size_full()
//             .flex()
//             .justify_center()
//             .items_center()
//             .bg(rgb(0x505050))
//             .border_1()
//             .border_color(rgb(0x0000ff))
//             .text_xl()
//             .text_color(rgb(0xffffff))
//             .child(format!("Hello, {}!", self.text))
//     }
// }
//
// fn main() {
//     // 创建 gpui 应用
//     application()
//         // 设置应用退出模式为：最后一个窗口关闭后再推出
//         .with_quit_mode(QuitMode::LastWindowClosed)
//         // 启动事件循环
//         .run(|cx: &mut App| {
//             // 设置窗口显示在哪：居中显示
//             let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
//             cx.open_window(
//                 WindowOptions {
//                     window_bounds: Some(WindowBounds::Windowed(bounds)),
//                     ..Default::default()
//                 },
//                 |_, cx| {
//                     // 创建组件并作为根视图
//                     cx.new(|_| HelloWorld {
//                         // 视图属性
//                         text: "World".into(),
//                     })
//                 },
//             )
//             .detach_and_log_err(cx);
//             // 激活窗口
//             cx.activate(true);
//         });
// }
