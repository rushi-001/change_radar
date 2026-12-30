use std::path::PathBuf;

use change_radar_core::{AppState, EngineEvent, IndexPhase, IndexProgress, event_channel};
use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, size,
};
use gpui_component::Root;

mod logger;

struct RadarView {
    state: AppState,
}

impl RadarView {
    fn new() -> Self {
        Self {
            state: AppState::default(),
        }
    }

    fn apply_event(&mut self, event: EngineEvent, cx: &mut Context<Self>) {
        self.state.apply(event);
        cx.notify();
    }

    fn status_text(&self) -> String {
        let Some(progress) = &self.state.index_progress else {
            return "Waiting for index progress".to_string();
        };
        match &progress.current_file {
            Some(current_file) => format!(
                "Indexing {} of {} files: {}",
                progress.completed_files,
                progress.total_files,
                current_file.display()
            ),
            None => format!(
                "Indexing {} of {} files",
                progress.completed_files, progress.total_files
            ),
        }
    }
}

impl Render for RadarView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .text_xl()
            .child(self.status_text())
    }
}

fn main() {
    let logger = logger::default_logger();
    logger.info(format_args!("starting GPUI"));
    gpui_platform::application().run(move |cx: &mut App| {
        logger.info(format_args!("GPUI launched"));
        gpui_component::init(cx);

        let (publisher, subscriber) = event_channel();
        let view = cx.new(|_| RadarView::new());
        let event_view = view.clone();

        cx.spawn(async move |cx| {
            while let Ok(event) = subscriber.receive().await {
                event_view.update(cx, |view, cx| view.apply_event(event, cx));
            }
        })
        .detach();

        let sample_event = EngineEvent::IndexProgress(IndexProgress {
            phase: IndexPhase::Parsing,
            completed_files: 1,
            total_files: 10,
            current_file: Some(PathBuf::from("src/main.rs")),
        });
        if publisher.publish(sample_event).is_err() {
            eprintln!("change-radar-app: event subscriber unavailable");
        }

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
            |window, cx| cx.new(|cx| Root::new(view, window, cx)),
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
