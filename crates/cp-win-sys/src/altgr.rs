use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayoutList, HKL, ToUnicodeEx, VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU, VK_SHIFT,
};

const DOWN: u8 = 0x80;

// without it a dead key would stay pending and land on the next letter typed
const LEAVE_THE_KEYBOARD_ALONE: u32 = 1 << 2;

pub fn typed(key: u8, shift: bool) -> Option<String> {
    installed()
        .into_iter()
        .find_map(|layout| typed_on(layout, key, shift))
}

fn installed() -> Vec<HKL> {
    let count = unsafe { GetKeyboardLayoutList(None) };
    let mut layouts = vec![HKL::default(); usize::try_from(count).unwrap_or(0)];
    let filled = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) };
    layouts.truncate(usize::try_from(filled).unwrap_or(0));
    layouts
}

fn typed_on(layout: HKL, key: u8, shift: bool) -> Option<String> {
    let mut held = [0u8; 256];
    for code in [VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU] {
        held[usize::from(code.0)] = DOWN;
    }
    if shift {
        held[usize::from(VK_SHIFT.0)] = DOWN;
    }
    held[usize::from(key)] = DOWN;
    let mut said = [0u16; 8];
    let count = unsafe {
        ToUnicodeEx(
            u32::from(key),
            0,
            &held,
            &mut said,
            LEAVE_THE_KEYBOARD_ALONE,
            Some(layout),
        )
    };
    written(count, &said)
}

// a negative count is a dead key, whose accent is in the buffer all the same
fn written(count: i32, said: &[u16]) -> Option<String> {
    let count = usize::try_from(count.unsigned_abs()).ok()?.min(said.len());
    let text = String::from_utf16_lossy(&said[..count]);
    let shows = text.chars().any(|one| !one.is_control() && one != ' ');
    shows.then_some(text)
}

#[cfg(test)]
#[path = "altgr_test.rs"]
mod tests;
