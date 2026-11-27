//! The guide drawn offscreen: no window reaches the screen and no app takes focus. AppKit views
//! need the main thread, so this target has its own `main`. With `GUIDE_SNAPSHOT_DIR` set it
//! also writes the 2x renders the README shows.

#[cfg(target_os = "macos")]
fn main() {
    use sam_permissions::{Pane, snapshot_png};
    use std::path::PathBuf;

    let app = std::env::var_os("GUIDE_APP")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/System/Applications/TextEdit.app"));
    let out = std::env::var_os("GUIDE_SNAPSHOT_DIR").map(PathBuf::from);
    // The panel width under a 702 pt Settings window, as in PermissionFlow's reference shots.
    let width = 472.0;
    let panes = [
        (Pane::Accessibility, "accessibility"),
        (Pane::InputMonitoring, "input-monitoring"),
        (Pane::ScreenRecording, "screen-recording"),
        (Pane::FullDiskAccess, "full-disk-access"),
        (Pane::Microphone, "microphone"),
        (Pane::Camera, "camera"),
        (Pane::LoginItems, "login-items"),
        (Pane::Automation("com.apple.finder"), "automation"),
        (Pane::LocationServices, "location"),
        (Pane::LocalNetwork, "local-network"),
        (Pane::Notifications, "notifications"),
    ];
    for (pane, name) in panes {
        for dark in [false, true] {
            let png = snapshot_png(pane, dark, width, &app).expect("the guide renders");
            // A PNG header, then the IHDR width and height at 2x.
            assert_eq!(&png[1..4], b"PNG");
            let wide = u32::from_be_bytes(png[16..20].try_into().unwrap());
            let high = u32::from_be_bytes(png[20..24].try_into().unwrap());
            assert_eq!(wide, 944, "{name}");
            assert!((150..=260).contains(&high), "{name} is {high} px high");
            if let Some(dir) = &out {
                let theme = if dark { "dark" } else { "light" };
                std::fs::write(dir.join(format!("{name}-{theme}.png")), &png).unwrap();
            }
        }
        // A read never prompts; off macOS and for the panes with no read it is None.
        let _ = sam_permissions::status(pane);
    }
    assert!(sam_permissions::status(Pane::LocalNetwork).is_none());
    println!("sam-permissions: {} renders ok", panes.len() * 2);
}

#[cfg(not(target_os = "macos"))]
fn main() {
    assert!(sam_permissions::status(sam_permissions::Pane::Accessibility).is_none());
}
