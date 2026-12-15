use objc2_core_foundation::{
    CFPreferencesAppSynchronize, CFPreferencesCopyAppValue, CFRetained, CFString,
};
use std::ffi::{CString, c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

const DOMAIN: &str = "com.apple.screencapture";
const LOCATION: &str = "location";
const XATTR_NOFOLLOW: c_int = 1;
const MARK_UP_TO: usize = 256;

unsafe extern "C" {
    fn getxattr(
        path: *const c_char,
        name: *const c_char,
        value: *mut c_void,
        size: usize,
        position: u32,
        options: c_int,
    ) -> isize;
}

pub fn location() -> Option<String> {
    let domain = CFString::from_str(DOMAIN);
    CFPreferencesAppSynchronize(&domain);
    let value = CFPreferencesCopyAppValue(&CFString::from_str(LOCATION), &domain)?;
    let said = value
        .downcast::<CFString>()
        .ok()
        .map(|one: CFRetained<CFString>| one.to_string())?;
    Some(if said.starts_with("file://") {
        crate::files::path_of(&said)
    } else {
        said
    })
}

pub fn folder() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(cp_core::shots::folder_from(
        location().as_deref(),
        &home,
        may_be_a_folder,
    ))
}

pub fn may_be_a_folder(path: &Path) -> bool {
    match std::fs::metadata(path) {
        Ok(meta) => meta.is_dir(),
        Err(why) => why.kind() != std::io::ErrorKind::NotFound,
    }
}

pub fn mark_of(path: &Path) -> Option<Vec<u8>> {
    let path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let name = CString::new(cp_core::shots::MARK).ok()?;
    let mut value = vec![0u8; MARK_UP_TO];
    let read = unsafe {
        getxattr(
            path.as_ptr(),
            name.as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
            0,
            XATTR_NOFOLLOW,
        )
    };
    let read = usize::try_from(read).ok()?;
    value.truncate(read);
    Some(value)
}

pub fn is_screen_capture(path: &Path) -> bool {
    mark_of(path).is_some_and(|value| cp_core::shots::marked_as_capture(&value))
}

#[cfg(test)]
#[path = "screenshots_test.rs"]
mod tests;
