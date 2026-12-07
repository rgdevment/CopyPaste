use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET, DeleteObject,
    FF_DONTCARE, FW_NORMAL, HFONT, OUT_DEFAULT_PRECIS,
};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetSystemMetrics, MSG, PM_REMOVE,
    PeekMessageW, SM_CXSCREEN, SM_CYSCREEN, SW_SHOWNOACTIVATE, SendMessageW, ShowWindow,
    TranslateMessage, WINDOW_STYLE, WM_SETFONT, WS_BORDER, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use windows::core::{PCWSTR, w};

const POLL: Duration = Duration::from_millis(30);
const CENTERED: u32 = 0x0001 | 0x0200;

pub struct Notice {
    done: Arc<AtomicBool>,
    shown: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Notice {
    pub fn after(delay: Duration, text: &str) -> Self {
        let done = Arc::new(AtomicBool::new(false));
        let shown = Arc::new(AtomicBool::new(false));
        let text = text.to_owned();
        let thread = {
            let done = Arc::clone(&done);
            let shown = Arc::clone(&shown);
            std::thread::Builder::new()
                .name("notice".to_owned())
                .spawn(move || held(delay, &text, &done, &shown))
                .ok()
        };
        Self {
            done,
            shown,
            thread,
        }
    }

    pub fn was_shown(&self) -> bool {
        self.shown.load(Ordering::SeqCst)
    }

    pub fn close(mut self) -> bool {
        self.closed();
        self.was_shown()
    }

    fn closed(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Notice {
    fn drop(&mut self) {
        self.closed();
    }
}

fn held(delay: Duration, text: &str, done: &AtomicBool, shown: &AtomicBool) {
    let until = Instant::now() + delay;
    while Instant::now() < until {
        if done.load(Ordering::SeqCst) {
            return;
        }
        std::thread::sleep(POLL);
    }
    if done.load(Ordering::SeqCst) {
        return;
    }
    let Some((window, font)) = opened(text) else {
        return;
    };
    shown.store(true, Ordering::SeqCst);
    while !done.load(Ordering::SeqCst) {
        let mut message = MSG::default();
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            let _ = unsafe { TranslateMessage(&message) };
            unsafe { DispatchMessageW(&message) };
        }
        std::thread::sleep(POLL);
    }
    let _ = unsafe { DestroyWindow(window) };
    let _ = unsafe { DeleteObject(font.into()) };
}

fn opened(text: &str) -> Option<(HWND, HFONT)> {
    let dpi = i32::try_from(unsafe { GetDpiForSystem() })
        .unwrap_or(96)
        .max(96);
    let scaled = |one: i32| one * dpi / 96;
    let (width, height) = (scaled(460), scaled(96));
    let x = (unsafe { GetSystemMetrics(SM_CXSCREEN) } - width) / 2;
    let y = (unsafe { GetSystemMetrics(SM_CYSCREEN) } - height) / 2;
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let style = WS_POPUP | WS_BORDER | WINDOW_STYLE(CENTERED);
    let window = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            w!("STATIC"),
            PCWSTR(wide.as_ptr()),
            style,
            x,
            y,
            width,
            height,
            None,
            None,
            None,
            None,
        )
    }
    .ok()?;
    let font = unsafe {
        CreateFontW(
            -scaled(16),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            FF_DONTCARE.0 as u32,
            w!("Segoe UI"),
        )
    };
    let _ = unsafe {
        SendMessageW(
            window,
            WM_SETFONT,
            Some(WPARAM(font.0 as usize)),
            Some(LPARAM(1)),
        )
    };
    let _ = unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    Some((window, font))
}

#[cfg(test)]
#[path = "notice_test.rs"]
mod tests;
