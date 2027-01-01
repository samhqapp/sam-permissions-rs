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
#[cfg(any(target_os = "macos", test))]
mod probes;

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
    /// True when the Settings list takes a dragged app. From macOS 27.3 all panes
    /// show instructions instead of a drag card.
    pub fn takes_drag(self) -> bool {
        #[cfg(target_os = "macos")]
        let version = macos::version();
        #[cfg(not(target_os = "macos"))]
        let version = (0, 0);
        self.takes_drag_on(version)
    }

    fn takes_drag_on(self, version: (isize, isize)) -> bool {
        match self {
            Pane::Accessibility
            | Pane::InputMonitoring
            | Pane::ScreenRecording
            | Pane::FullDiskAccess => version < (27, 3),
            _ => false,
        }
    }

    #[cfg(any(target_os = "macos", test))]
    fn card_text(
        self,
        app: &str,
        version: (isize, isize),
        app_name_of: impl FnOnce(&str) -> String,
    ) -> String {
        match self {
            pane if pane.takes_drag_on(version) => app.to_owned(),
            Pane::Accessibility => {
                format!(
                    "Turn on {app}. If missing, click + and select {app} under Recently Requested or Choose App…"
                )
            }
            Pane::InputMonitoring => {
                format!("Turn on {app}. If it’s missing, click + to add it.")
            }
            Pane::ScreenRecording => {
                format!("Turn on {app} in the upper list. If missing, click + there to add it.")
            }
            Pane::FullDiskAccess => {
                format!(
                    "Click Full Disk Access, then + to add {app}. Choose Bypass System Protections."
                )
            }
            Pane::LocalNetwork if version >= (27, 3) => {
                format!("Click Local Network, then turn on the switch next to {app}.")
            }
            Pane::Automation(target) => format!("Turn on {} under {app}.", app_name_of(target)),
            Pane::Notifications => "Turn on Allow notifications.".into(),
            _ => format!("Turn on the switch next to {app}."),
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
            Pane::LoginItems => {
                "x-apple.systempreferences:com.apple.LoginItems-Settings.extension".into()
            }
            Pane::Notifications => {
                format!(
                    "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id={bundle_id}"
                )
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
/// bottom left of the main screen), such as the center of the button the user clicked. A point
/// that is not finite, or lies far outside any screen, is ignored: the guide then flies in from
/// the mouse pointer.
pub fn show_from(pane: Pane, point: (f64, f64)) {
    #[cfg(target_os = "macos")]
    macos::show(pane, placeable(point));
    #[cfg(not(target_os = "macos"))]
    let _ = (pane, point);
}

/// AppKit raises an exception for a window frame that holds NaN or leaves its integer range.
#[cfg(any(target_os = "macos", test))]
fn placeable(point: (f64, f64)) -> Option<(f64, f64)> {
    let fits = |value: f64| value.abs() <= 1e9;
    (fits(point.0) && fits(point.1)).then_some(point)
}

/// Closes the guide if it is on screen. It also closes by itself when Settings closes, when
/// [`status`] reads granted, when the user clicks its close button, or after 10 minutes.
pub fn close() {
    #[cfg(target_os = "macos")]
    macos::close();
}

/// Whether this app holds `pane`, read live and without ever prompting. `Some(false)` means
/// access is denied or has yet to be granted. `None` means the status is unavailable, including
/// when an Automation target is stopped or the Full Disk Access database is missing.
/// Local Network and Notifications always return `None`, as does every pane off macOS.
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

#[cfg(test)]
mod tests {
    use super::Pane;

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn all_panes_are_inert_off_macos() {
        let check = || {
            for pane in [
                Pane::Accessibility,
                Pane::InputMonitoring,
                Pane::ScreenRecording,
                Pane::FullDiskAccess,
                Pane::Microphone,
                Pane::Camera,
                Pane::LoginItems,
                Pane::Automation("com.apple.finder"),
                Pane::LocationServices,
                Pane::LocalNetwork,
                Pane::Notifications,
            ] {
                super::open(pane);
                super::show(pane);
                super::show_from(pane, (0.0, 0.0));
                assert_eq!(super::status(pane), None, "{pane:?}");
                super::close();
            }
        };
        let worker = std::thread::spawn(check);
        check();
        worker.join().unwrap();
    }

    #[test]
    fn a_point_appkit_cannot_place_falls_back_to_the_pointer() {
        assert_eq!(super::placeable((640.0, -360.5)), Some((640.0, -360.5)));
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e10, -1e10] {
            assert_eq!(super::placeable((bad, 0.0)), None, "x = {bad}");
            assert_eq!(super::placeable((0.0, bad)), None, "y = {bad}");
        }
    }

    #[test]
    fn every_pane_links_to_its_settings_page() {
        let privacy = "x-apple.systempreferences:com.apple.preference.security?Privacy_";
        let cases = [
            (Pane::Accessibility, format!("{privacy}Accessibility")),
            (Pane::InputMonitoring, format!("{privacy}ListenEvent")),
            (Pane::ScreenRecording, format!("{privacy}ScreenCapture")),
            (Pane::FullDiskAccess, format!("{privacy}AllFiles")),
            (Pane::Microphone, format!("{privacy}Microphone")),
            (Pane::Camera, format!("{privacy}Camera")),
            (
                Pane::Automation("com.apple.finder"),
                format!("{privacy}Automation"),
            ),
            (Pane::LocationServices, format!("{privacy}LocationServices")),
            (Pane::LocalNetwork, format!("{privacy}LocalNetwork")),
            (
                Pane::LoginItems,
                "x-apple.systempreferences:com.apple.LoginItems-Settings.extension".into(),
            ),
        ];
        for (pane, link) in cases {
            // Only the Notifications link names the app.
            assert_eq!(pane.settings_url("app.samhq.hushpen"), link, "{pane:?}");
            assert_eq!(pane.settings_url(""), link, "{pane:?}");
        }
        assert_eq!(
            Pane::Notifications.settings_url("app.samhq.hushpen"),
            "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=app.samhq.hushpen"
        );
    }

    #[test]
    fn guide_cards_follow_macos_version() {
        let switch = "Turn on the switch next to Hushpen.";
        let cases = [
            (
                Pane::Accessibility,
                true,
                "Hushpen",
                "Turn on Hushpen. If missing, click + and select Hushpen under Recently Requested or Choose App…",
            ),
            (
                Pane::InputMonitoring,
                true,
                "Hushpen",
                "Turn on Hushpen. If it’s missing, click + to add it.",
            ),
            (
                Pane::ScreenRecording,
                true,
                "Hushpen",
                "Turn on Hushpen in the upper list. If missing, click + there to add it.",
            ),
            (
                Pane::FullDiskAccess,
                true,
                "Hushpen",
                "Click Full Disk Access, then + to add Hushpen. Choose Bypass System Protections.",
            ),
            (
                Pane::LocalNetwork,
                false,
                switch,
                "Click Local Network, then turn on the switch next to Hushpen.",
            ),
            (Pane::Camera, false, switch, switch),
            (Pane::Microphone, false, switch, switch),
            (Pane::LoginItems, false, switch, switch),
            (Pane::LocationServices, false, switch, switch),
            (
                Pane::Automation("com.apple.finder"),
                false,
                "Turn on Finder under Hushpen.",
                "Turn on Finder under Hushpen.",
            ),
            (
                Pane::Notifications,
                false,
                "Turn on Allow notifications.",
                "Turn on Allow notifications.",
            ),
        ];
        // NSProcessInfo supplies only major and minor to the guide.
        for (major, minor, patch, modern) in [
            (26, 5, 0, false),
            (27, 2, 9, false),
            (27, 3, 0, true),
            (27, 3, 1, true),
            (28, 0, 0, true),
        ] {
            let version = (major, minor);
            for (pane, dragged, old, new) in cases {
                let case = format!("{pane:?} on {major}.{minor}.{patch}");
                assert_eq!(pane.takes_drag_on(version), dragged && !modern, "{case}");
                let text = pane.card_text("Hushpen", version, |_| "Finder".into());
                assert_eq!(text, if modern { new } else { old }, "{case}");
            }
        }
    }
}
