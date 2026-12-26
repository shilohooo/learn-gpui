mod app;
mod components;
pub mod model;
mod themes;

use app::DeveloperApp;
use gpui_kit::*;

actions!(layout_styling, [Quit]);

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        let task = open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::centered(
                    None,
                    Size::new(px(1280.), px(720.)),
                    cx,
                )),
                ..WindowOptions::default()
            },
            cx,
            |window, cx| {
                window.set_window_title("GPUI Layout & Styling");

                cx.new(|_| DeveloperApp::new())
            },
        );

        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);

        cx.on_action(|_: &Quit, cx| cx.quit());

        cx.spawn(async move |_| {
            task.await.expect("Failed to open window");
        })
        .detach();
    })
}
