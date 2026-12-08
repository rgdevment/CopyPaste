use super::*;

#[test]
fn the_image_starts_below_the_code_it_holds() {
    let at = base().expect("the running program has an image");
    let code = base as fn() -> Option<usize> as usize;
    assert!(code > at, "{code:x} sits after {at:x}");
    assert!(
        code - at < cp_core::note::IMAGE_AT_MOST,
        "{code:x} is within reach of {at:x}"
    );
}
