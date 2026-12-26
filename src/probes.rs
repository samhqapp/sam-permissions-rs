//! The parts of macOS permission checks that can be tested without Apple frameworks.

use std::{cell::Cell, io, path::Path};

/// A synchronous permission read can run a callback that replaces the guide.
pub(super) fn granted_while_active(
    closing: &Cell<bool>,
    read: impl FnOnce() -> Option<bool>,
) -> bool {
    if closing.get() {
        return false;
    }
    let granted = read() == Some(true);
    granted && !closing.get()
}

/// AEDataModel.h packs the handle directly after the four-byte type, even on 64-bit Macs.
#[repr(C, packed(2))]
pub(super) struct AEDesc {
    descriptor_type: u32,
    data_handle: *mut std::ffi::c_void,
}

impl AEDesc {
    /// Not a derived `Default`: raw pointers implement it only from Rust 1.88, past the 1.85
    /// this crate supports.
    pub(super) const NULL: Self = Self {
        descriptor_type: 0,
        data_handle: std::ptr::null_mut(),
    };
}

pub(super) fn automation_status(code: i32) -> Option<bool> {
    const EVENT_NOT_PERMITTED: i32 = -1743;
    const WOULD_REQUIRE_CONSENT: i32 = -1744;
    match code {
        0 => Some(true),
        EVENT_NOT_PERMITTED | WOULD_REQUIRE_CONSENT => Some(false),
        _ => None,
    }
}

pub(super) fn disk_status(path: &Path) -> Option<bool> {
    if !path.is_absolute() {
        return None;
    }
    // On Unix a directory can open successfully, and opening a FIFO may block the UI.
    match path.symlink_metadata() {
        Ok(info) if info.is_file() => match std::fs::File::open(path) {
            Ok(_) => Some(true),
            Err(error) => disk_error(error),
        },
        Ok(_) => None,
        Err(error) => disk_error(error),
    }
}

fn disk_error(error: io::Error) -> Option<bool> {
    (error.kind() == io::ErrorKind::PermissionDenied).then_some(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn a_grant_cannot_close_a_replacement_guide() {
        let closing = Cell::new(false);
        assert!(granted_while_active(&closing, || Some(true)));
        assert!(!granted_while_active(&closing, || None));
        assert!(!granted_while_active(&closing, || Some(false)));
        assert!(!granted_while_active(&closing, || {
            closing.set(true);
            Some(true)
        }));
        assert!(!granted_while_active(&closing, || panic!("stale read")));
    }

    #[test]
    fn descriptor_matches_ae_data_model() {
        assert_eq!(offset_of!(AEDesc, data_handle), 4);
        assert_eq!(size_of::<AEDesc>(), 4 + size_of::<*mut std::ffi::c_void>());
        assert_eq!(align_of::<AEDesc>(), 2);
        let null = AEDesc::NULL;
        assert_eq!({ null.descriptor_type }, 0);
        assert!({ null.data_handle }.is_null());
    }

    #[test]
    fn automation_distinguishes_denial_from_probe_failure() {
        assert_eq!(automation_status(0), Some(true));
        assert_eq!(automation_status(-1743), Some(false));
        assert_eq!(automation_status(-1744), Some(false));
        assert_eq!(automation_status(-600), None); // target is not running
        assert_eq!(automation_status(-1712), None); // timeout
    }

    #[test]
    fn disk_probe_requires_a_readable_regular_file() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(disk_status(&root.join("Cargo.toml")), Some(true));
        assert_eq!(disk_status(root), None);
        assert_eq!(disk_status(&root.join("Cargo.toml/TCC.db")), None);
        assert_eq!(disk_status(Path::new("Cargo.toml")), None);
        assert_eq!(
            disk_error(io::ErrorKind::PermissionDenied.into()),
            Some(false)
        );
        assert_eq!(disk_error(io::ErrorKind::NotFound.into()), None);
        assert_eq!(disk_error(io::ErrorKind::Interrupted.into()), None);
    }
}
