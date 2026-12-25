//! A GPUI window with one button per permission. A click opens the Settings page and the guide.
//! Run it with `cargo run -p sam-permissions-gpui-example`.

use gpui_kit::{
    App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};
use sam_permissions::Pane;

const PANES: [(Pane, &str); 11] = [
    (Pane::Accessibility, "Accessibility"),
    (Pane::InputMonitoring, "Input Monitoring"),
    (Pane::ScreenRecording, "Screen Recording"),
    (Pane::FullDiskAccess, "Full Disk Access"),
    (Pane::Microphone, "Microphone"),
    (Pane::Camera, "Camera"),
    (Pane::LoginItems, "Login Items"),
    (Pane::Automation("com.apple.finder"), "Automation (Finder)"),
    (Pane::LocationServices, "Location Services"),
    (Pane::LocalNetwork, "Local Network"),
    (Pane::Notifications, "Notifications"),
];

struct Permissions;

impl Render for Permissions {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .gap_2()
            .flex()
            .flex_col()
            .bg(rgb(0x1e1e1e))
            .text_color(rgb(0xffffff))
            .children(PANES.iter().enumerate().map(|(index, (pane, name))| {
                let pane = *pane;
                let state = match sam_permissions::status(pane) {
                    Some(true) => "allowed",
                    Some(false) => "not allowed",
                    None => "no status",
                };
                div()
                    .id(index)
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x2d2d2d))
                    .hover(|style| style.bg(rgb(0x3a3a3a)))
                    .child(SharedString::from(format!("{name}: {state}")))
                    // GPUI runs click handlers on the main thread, which the guide needs.
                    .on_click(move |_, _, _| sam_permissions::open(pane))
            }))
    }
}

fn main() {
    gpui_kit::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(360.0), px(480.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Permissions),
        )
        .unwrap();
    });
}
