unsafe extern "C" {
    fn _dyld_get_image_header(index: u32) -> *const std::ffi::c_void;
}

pub fn base() -> Option<usize> {
    let header = unsafe { _dyld_get_image_header(0) };
    (!header.is_null()).then_some(header as usize)
}

#[cfg(test)]
#[path = "image_test.rs"]
mod tests;
