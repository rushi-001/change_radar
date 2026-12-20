use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use gpui_component::Root;

struct HelloView;

impl Render for HelloView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .text_xl()
            .child("Hello from Change Radar (GPUI)")
    }
}

fn main() {
    eprintln!("change-radar-app: starting GPUI");
    gpui_platform::application().run(|cx: &mut App| {
        eprintln!("change-radar-app: GPUI launched");
        gpui_component::init(cx);

        let bounds = Bounds::centered(None, size(px(900.), px(600.)), cx);
        let window = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Change Radar".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|_| HelloView);
                cx.new(|cx| Root::new(view, window, cx))
            },
        );

        cx.spawn(async move |_cx| match window.await {
            Ok(_) => eprintln!("change-radar-app: window opened"),
            Err(e) => eprintln!("change-radar-app: open_window failed: {e:?}"),
        })
        .detach();

        cx.activate(true);
        eprintln!("change-radar-app: window requested");
    });
}
