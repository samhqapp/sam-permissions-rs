//! A floating guide beside macOS System Settings. It sits under the Settings window, follows it,
//! and tells the user what to do: drag the app into the list, or turn on one switch.
//!
//! It needs no permission itself. It reads the Settings window from window-server bounds
//! (`CGWindowListCopyWindowInfo`), never from Accessibility, and it never takes focus, so it
//! works from any UI toolkit: GPUI, Tauri, iced, egui, or plain AppKit.
//!
//! ```no_run
//! use sam_permissions::Pane;
//!
//! // On the main thread, from a button click:
//! sam_permissions::open(Pane::Accessibility);
//! // Later, to update your own UI:
//! let allowed = sam_permissions::status(Pane::Accessibility); // Some(true) once granted
//! # let _ = allowed;
//! ```
//!
//! On Linux and Windows every call does nothing and [`status`] returns `None`, so a
//! cross-platform app compiles without `cfg` checks.
//!
//! The look and the follow rules are a port of the drag panel of
//! [PermissionFlow](https://github.com/jaywcjlove/PermissionFlow) by jaywcjlove (MIT).

#[cfg(target_os = "macos")]
mod macos;

/// A System Settings page the guide can point at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pane {
    Accessibility,
    InputMonitoring,
    ScreenRecording,
    FullDiskAccess,
    Microphone,
    Camera,
    /// Login Items & Extensions, such as an `SMAppService` helper waiting for approval.
    LoginItems,
    /// Apple Events to another app, by its bundle id, such as `"com.apple.finder"`.
    Automation(&'static str),
    LocationServices,
    LocalNetwork,
    /// This app's own Notifications page.
    Notifications,
}

impl Pane {
    /// True when the Settings list takes a dragged app, so the guide shows the drag card. The
    /// other lists hold only apps that asked, so the guide shows one plain line. Full Disk Access
    /// takes no drag from macOS 27.3.
    pub fn takes_drag(self) -> bool {
        #[cfg(target_os = "macos")]
        let version = macos::version();
        #[cfg(not(target_os = "macos"))]
        let version = (0, 0);
        self.takes_drag_on(version)
    }

    fn takes_drag_on(self, version: (isize, isize)) -> bool {
        match self {
            Pane::Accessibility | Pane::InputMonitoring | Pane::ScreenRecording => true,
            Pane::FullDiskAccess => version < (27, 3),
            _ => false,
        }
    }

    /// The `x-apple.systempreferences:` link that opens this page. `bundle_id` is only used by
    /// [`Pane::Notifications`], whose link names the app.
    ///
    /// From macOS 27.3 the links of [`Pane::FullDiskAccess`] (macOS stops it on purpose) and
    /// [`Pane::LocalNetwork`] (not a known anchor) open only the Privacy & Security list. The
    /// guide then names the row to click.
    pub fn settings_url(self, bundle_id: &str) -> String {
        let privacy = "x-apple.systempreferences:com.apple.preference.security?Privacy_";
        match self {
            Pane::Accessibility => format!("{privacy}Accessibility"),
            Pane::InputMonitoring => format!("{privacy}ListenEvent"),
            Pane::ScreenRecording => format!("{privacy}ScreenCapture"),
            Pane::FullDiskAccess => format!("{privacy}AllFiles"),
            Pane::Microphone => format!("{privacy}Microphone"),
            Pane::Camera => format!("{privacy}Camera"),
            Pane::Automation(_) => format!("{privacy}Automation"),
            Pane::LocationServices => format!("{privacy}LocationServices"),
            Pane::LocalNetwork => format!("{privacy}LocalNetwork"),
            Pane::LoginItems => "x-apple.systempreferences:com.apple.LoginItems-Settings.extension".into(),
            Pane::Notifications => {
                format!("x-apple.systempreferences:com.apple.Notifications-Settings.extension?id={bundle_id}")
            }
        }
    }
}

/// Opens the Settings page of `pane` and shows the guide beside it. Call it on the main thread.
pub fn open(pane: Pane) {
    #[cfg(target_os = "macos")]
    macos::open(pane);
    #[cfg(not(target_os = "macos"))]
    let _ = pane;
}

/// Shows the guide for `pane` when your app opened the Settings page itself. It flies in from
/// the mouse pointer. A guide still on screen closes first. Call it on the main thread.
pub fn show(pane: Pane) {
    #[cfg(target_os = "macos")]
    macos::show(pane, None);
    #[cfg(not(target_os = "macos"))]
    let _ = pane;
}

/// Like [`show`], but the guide flies in from `point`, in AppKit screen points (origin at the
/// bottom left of the main screen), such as the center of the button the user clicked.
pub fn show_from(pane: Pane, point: (f64, f64)) {
    #[cfg(target_os = "macos")]
    macos::show(pane, Some(point));
    #[cfg(not(target_os = "macos"))]
    let _ = (pane, point);
}

/// Closes the guide if it is on screen. It also closes by itself when Settings closes, when
/// [`status`] reads granted, when the user clicks its close button, or after 10 minutes.
pub fn close() {
    #[cfg(target_os = "macos")]
    macos::close();
}

/// Whether this app holds `pane`, read live and without ever prompting. `None` when macOS has
/// no such read: Local Network and Notifications, and every pane off macOS.
///
/// Screen Recording comes from `CGPreflightScreenCaptureAccess`, which macOS caches per process:
/// a grant shows only after a relaunch.
pub fn status(pane: Pane) -> Option<bool> {
    #[cfg(target_os = "macos")]
    return macos::status(pane);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = pane;
        None
    }
}

/// The guide for `pane` drawn offscreen at 2x as a PNG, `width` points wide, for screenshots
/// and look checks. `app` is the bundle it shows. The window-server blur does not exist
/// offscreen, so a flat fill stands in for it. Call it on the main thread.
#[cfg(target_os = "macos")]
#[doc(hidden)]
pub fn snapshot_png(pane: Pane, dark: bool, width: f64, app: &std::path::Path) -> Option<Vec<u8>> {
    macos::snapshot_png(pane, dark, width, app)
}
