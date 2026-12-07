use std::sync::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR, SM_CXSMICON, SendMessageW,
    WM_SETICON,
};

const ICON_FORMAT: u32 = 0x0003_0000;

static MADE: Mutex<Vec<(usize, u32, isize)>> = Mutex::new(Vec::new());

pub fn frames(ico: &[u8]) -> Vec<(u32, &[u8])> {
    let word = |at: usize| {
        ico.get(at..at + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
    };
    let long = |at: usize| {
        ico.get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    if word(0) != Some(0) || word(2) != Some(1) {
        return Vec::new();
    }
    let count = usize::from(word(4).unwrap_or(0));
    (0..count)
        .filter_map(|index| {
            let entry = 6 + index * 16;
            let width = *ico.get(entry)?;
            let side = if width == 0 { 256 } else { u32::from(width) };
            let (size, offset) = (long(entry + 8)?, long(entry + 12)?);
            Some((side, ico.get(offset..offset.checked_add(size)?)?))
        })
        .collect()
}

pub fn pick(ico: &[u8], wanted: u32) -> Option<(u32, &[u8])> {
    let all = frames(ico);
    let larger = all
        .iter()
        .filter(|(side, _)| *side >= wanted)
        .min_by_key(|(side, _)| *side);
    larger
        .or_else(|| all.iter().max_by_key(|(side, _)| *side))
        .copied()
}

pub fn system_dpi() -> u32 {
    match unsafe { GetDpiForSystem() } {
        0 => 96,
        dpi => dpi,
    }
}

pub fn sides(dpi: u32) -> (u32, u32) {
    let small = u32::try_from(unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi) })
        .ok()
        .filter(|side| *side > 0)
        .unwrap_or(16 * dpi.max(96) / 96);
    (small, small * 3 / 2)
}

fn icon_of(ico: &'static [u8], side: u32) -> Option<isize> {
    let key = ico.as_ptr() as usize;
    let mut made = MADE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, _, icon)) = made
        .iter()
        .find(|(made_from, made_side, _)| *made_from == key && *made_side == side)
    {
        return Some(*icon);
    }
    let (_, bytes) = pick(ico, side).filter(|(found, _)| *found >= side)?;
    let edge = i32::try_from(side).ok()?;
    let icon =
        unsafe { CreateIconFromResourceEx(bytes, true, ICON_FORMAT, edge, edge, LR_DEFAULTCOLOR) }
            .ok()?;
    let raw = icon.0 as isize;
    made.push((key, side, raw));
    Some(raw)
}

pub fn wear(window: isize, ico: &'static [u8]) -> bool {
    let hwnd = HWND(window as *mut std::ffi::c_void);
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let (small, big) = sides(if dpi == 0 { 96 } else { dpi });
    let mut worn = true;
    for (kind, side) in [(ICON_SMALL, small), (ICON_BIG, big)] {
        let Some(icon) = icon_of(ico, side) else {
            worn = false;
            continue;
        };
        unsafe {
            SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(kind as usize)),
                Some(LPARAM(icon)),
            )
        };
    }
    worn
}

#[cfg(test)]
#[path = "badge_test.rs"]
mod tests;
