use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    NIF_GUID, NIF_TIP, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::core::{GUID, PCWSTR, w};

const ROOM: usize = 128;

pub fn tip_text(said: &str) -> [u16; ROOM] {
    let mut kept: Vec<u16> = said.encode_utf16().take(ROOM - 1).collect();
    if kept
        .last()
        .is_some_and(|unit| (0xD800..0xDC00).contains(unit))
    {
        kept.pop();
    }
    let mut tip = [0u16; ROOM];
    tip[..kept.len()].copy_from_slice(&kept);
    tip
}

pub fn retip(window: isize, guid: u128, said: &str) -> bool {
    let data = NOTIFYICONDATAW {
        cbSize: u32::try_from(size_of::<NOTIFYICONDATAW>()).unwrap_or(u32::MAX),
        hWnd: HWND(window as *mut _),
        uFlags: NIF_TIP | NIF_GUID,
        szTip: tip_text(said),
        guidItem: GUID::from_u128(guid),
        ..Default::default()
    };
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &raw const data) }.as_bool()
}

pub fn taskbar_up() -> bool {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }
        .is_ok_and(|found| !found.is_invalid())
}

#[cfg(test)]
#[path = "notify_test.rs"]
mod tests;
