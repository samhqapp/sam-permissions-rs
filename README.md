# sam-permissions

A small floating guide that sits under macOS System Settings and shows your users how to grant a permission.
Pure Rust (objc2 + AppKit), no Swift runtime, and it needs **no permission itself**.

![The guide for the Accessibility page](docs/accessibility-light.png)

The guide under the real System Settings window (a live capture of the GPUI example, Accessibility page):

![The guide docked under the real System Settings window](docs/live.png)

It is a Rust port of [PermissionFlow](https://github.com/jaywcjlove/PermissionFlow) by jaywcjlove.
It works with any UI toolkit: GPUI, Tauri, iced, egui, or plain AppKit.

## What the user sees

<img src="docs/art/guide.png" width="800" alt="The guide docks below System Settings. Drag the app from the guide into the Accessibility list. The guide follows the window and closes when it detects access.">

1. Your app calls `sam_permissions::open(Pane::Accessibility)`.
2. System Settings opens on the right page. The guide flies in from the mouse pointer and docks under the Settings window.
3. The user drags your app from the guide into the list (or, on pages that do not take a drag, follows one plain line).
4. The guide follows the Settings window when it moves, and closes itself once the permission reads granted, when Settings closes, or when the user clicks its close button.

| Drag card (Screen Recording) | One plain line (Microphone) | Automation |
|---|---|---|
| ![](docs/screen-recording-light.png) | ![](docs/microphone-light.png) | ![](docs/automation-light.png) |
| ![](docs/screen-recording-dark.png) | ![](docs/microphone-dark.png) | ![](docs/automation-dark.png) |

<details>
<summary>Every page, light and dark</summary>

| Light | Dark |
|---|---|
| ![](docs/accessibility-light.png) | ![](docs/accessibility-dark.png) |
| ![](docs/input-monitoring-light.png) | ![](docs/input-monitoring-dark.png) |
| ![](docs/full-disk-access-light.png) | ![](docs/full-disk-access-dark.png) |
| ![](docs/camera-light.png) | ![](docs/camera-dark.png) |
| ![](docs/login-items-light.png) | ![](docs/login-items-dark.png) |
| ![](docs/location-light.png) | ![](docs/location-dark.png) |
| ![](docs/local-network-light.png) | ![](docs/local-network-dark.png) |
| ![](docs/notifications-light.png) | ![](docs/notifications-dark.png) |

</details>

## Install

```toml
[dependencies]
sam-permissions = "0.1"
```

## Usage

```rust
use sam_permissions::Pane;

// From a button click, on the main thread:
sam_permissions::open(Pane::Accessibility);

// Your app opened Settings itself? Show only the guide:
sam_permissions::show(Pane::Microphone);

// Read the state for your own UI. It never prompts.
let allowed: Option<bool> = sam_permissions::status(Pane::Accessibility);

sam_permissions::close();
```

All calls must run on the main thread. On Linux and Windows every call does nothing and
`status` returns `None`, so a cross-platform app compiles without `cfg` checks.

On macOS, `Some(false)` means access is denied or still needs consent. `None` means the
check could not determine access. For example, the Automation target may have quit, or
the Full Disk Access check may be unable to find the user's TCC database.

## GPUI

GPUI runs click handlers on the main thread, so you can call the guide straight from `on_click`:

```rust
div()
    .id("allow-accessibility")
    .child("Allow Accessibility")
    .on_click(|_, _, _| sam_permissions::open(Pane::Accessibility))
```

A full window with one button per page is in [`examples/gpui`](examples/gpui/src/main.rs):

```sh
cargo run -p sam-permissions-gpui-example
```

## Pages

<img src="docs/art/panes.png" width="800" alt="Accessibility, Input Monitoring, Screen Recording and Full Disk Access show a drag card. Other panes show a single instruction, such as turning on the app’s Microphone switch.">

| `Pane` | Guide | `status` reads |
|---|---|---|
| `Accessibility` | drag card, then + instructions from macOS 27.3 | `AXIsProcessTrusted` |
| `InputMonitoring` | drag card, then switch or + from macOS 27.3 | `IOHIDCheckAccess` |
| `ScreenRecording` | drag card, then upper list switch or + from macOS 27.3 | `CGPreflightScreenCaptureAccess` (macOS caches it until relaunch) |
| `FullDiskAccess` | drag card; one line from macOS 27.3 | can this process open the TCC database |
| `Microphone` | one line | `AVCaptureDevice` status |
| `Camera` | one line | `AVCaptureDevice` status |
| `LoginItems` | one line | `SMAppService.mainApp` status |
| `Automation("com.apple.finder")` | one line | `AEDeterminePermissionToAutomateTarget`, never asks |
| `LocationServices` | one line | `CLLocationManager` status |
| `LocalNetwork` | one line | `None`, macOS has no read |
| `Notifications` | one line | `None` for now |

The drag card shows only where the Settings list takes a dragged app. From macOS 27.3
all panes show instructions. On those versions the Full Disk Access and Local
Network links open only the Privacy & Security list, so their line names the row to click.

## Needs no extra permission

Many guides follow the Settings window through the Accessibility API, so the guide for
Accessibility would itself need Accessibility. This one does not:

- It finds the Settings window from window-server bounds (`CGWindowListCopyWindowInfo`), which
  any app can read without asking.
- The panel is a non-activating `NSPanel` that never becomes key, so it never takes focus from
  Settings.
- Every `status` read uses the read-only call of its framework. None of them shows a prompt.

## How it differs from `permission-flow`

[`permission-flow`](https://crates.io/crates/permission-flow) wraps the Swift PermissionFlow package.
This crate is pure Rust: no Swift runtime, no `rpath` line in your `build.rs`.
It also covers Microphone, Camera, Login Items, Automation, Location, Local Network, and
Notifications, and it ships a GPUI example.

## Credits

The panel look, placement, arrow animation, and drag behavior are ported from
[PermissionFlow](https://github.com/jaywcjlove/PermissionFlow) by jaywcjlove, under the MIT license.
Its notice is in [LICENSE](LICENSE).

## License

MIT

## Live screenshot

The images above are real offscreen renders of the panel code (`tests/render.rs`). The
window-server blur does not exist offscreen, so a flat fill stands in for it. To regenerate them:

```sh
GUIDE_SNAPSHOT_DIR=docs cargo test --test render
```

A shot of the guide under the real System Settings window needs a GUI run of the GPUI example.
It is still to come (`docs/live.png`).
