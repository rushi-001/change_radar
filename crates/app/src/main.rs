use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use gpui_component::Root;

mod logger;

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
    let logger = logger::default_logger();
    logger.info(format_args!("starting GPUI"));
    gpui_platform::application().run(move |cx: &mut App| {
        logger.info(format_args!("GPUI launched"));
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

        let window_logger = logger;
        cx.spawn(async move |_cx| match window.await {
            Ok(_) => window_logger.info(format_args!("window opened")),
            Err(e) => window_logger.error(format_args!("open_window failed: {e:?}")),
        })
        .detach();

        cx.activate(true);
        logger.info(format_args!("window requested"));
    });
}
