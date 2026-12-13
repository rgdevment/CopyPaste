use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, MAP_VIRTUAL_KEY_TYPE,
    MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};

pub const OURS: usize = 0x0C0B_9A57;

const VK_V: VIRTUAL_KEY = VIRTUAL_KEY(b'V' as u16);

const VK_UNASSIGNED: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);

pub fn mask_batch() -> Vec<INPUT> {
    vec![key(VK_UNASSIGNED, false), key(VK_UNASSIGNED, true)]
}

const MENU_OPENERS: [VIRTUAL_KEY; 3] = [VK_MENU, VK_LWIN, VK_RWIN];

const MODIFIERS: [VIRTUAL_KEY; 5] = [VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_CONTROL];

pub fn mask_menu() -> bool {
    if !MENU_OPENERS.into_iter().any(pressed) {
        return true;
    }
    send(&mask_batch())
}

pub fn paste_batch() -> Vec<INPUT> {
    paste_batch_with(pressed)
}

fn paste_batch_with(held: impl Fn(VIRTUAL_KEY) -> bool) -> Vec<INPUT> {
    let down: Vec<VIRTUAL_KEY> = MODIFIERS.into_iter().filter(|code| held(*code)).collect();
    let mut batch = Vec::with_capacity(11);
    if down.iter().any(|code| MENU_OPENERS.contains(code)) {
        batch.extend(mask_batch());
    }
    for code in down {
        batch.push(key(code, true));
    }
    batch.push(key(VK_CONTROL, false));
    batch.push(key(VK_V, false));
    batch.push(key(VK_V, true));
    batch.push(key(VK_CONTROL, true));
    batch
}

fn key(code: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }

    let scan = unsafe { MapVirtualKeyW(u32::from(code.0), MAP_VIRTUAL_KEY_TYPE(0)) } as u16;
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                wVk: code,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OURS,
            },
        },
    }
}

pub fn send(batch: &[INPUT]) -> bool {
    let sent = unsafe { SendInput(batch, std::mem::size_of::<INPUT>() as i32) };
    sent as usize == batch.len()
}

pub fn modifiers_still_held() -> bool {
    MODIFIERS.into_iter().any(pressed)
}

fn pressed(code: VIRTUAL_KEY) -> bool {
    let state =
        unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(i32::from(code.0)) };
    state as u16 & 0x8000 != 0
}

#[cfg(test)]
#[path = "keystroke_test.rs"]
mod tests;
