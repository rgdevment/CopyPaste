use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::Security::{
    GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenIntegrityLevel,
};
use windows::Win32::System::Threading::{
    AttachThreadInput, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, GUITHREADINFO, GWL_EXSTYLE, GetForegroundWindow, GetGUIThreadInfo,
    GetWindowLongPtrW, IsWindow, SMTO_ABORTIFHUNG, SMTO_BLOCK, SendMessageTimeoutW,
    SetForegroundWindow, SetWindowLongPtrW, WM_NULL, WS_EX_NOACTIVATE,
};

use crate::source::process_of;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub window: HWND,
    pub focus: Option<HWND>,
    pub focus_kept: bool,
    pub thread: u32,
}

pub fn foreground() -> Option<HWND> {
    let window = unsafe { GetForegroundWindow() };
    (!window.is_invalid()).then_some(window)
}

pub fn foreground_root() -> Option<HWND> {
    let window = foreground()?;
    let root = unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetAncestor(
            window,
            windows::Win32::UI::WindowsAndMessaging::GA_ROOTOWNER,
        )
    };
    Some(if root.is_invalid() { window } else { root })
}

pub fn capture_target() -> Option<Target> {
    let window = foreground()?;

    let thread =
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(window, None) };
    Some(Target {
        window,
        focus: inner_focus(thread),
        focus_kept: false,
        thread,
    })
}

pub fn let_it_come_forward(pid: u32) -> bool {
    unsafe { AllowSetForegroundWindow(pid) }.is_ok()
}

pub fn process_of_is_ours(window: HWND) -> bool {
    process_of(window) == Some(std::process::id())
}

pub fn ahead() -> isize {
    ahead_besides(&[std::process::id()])
}

pub fn ahead_besides(ours: &[u32]) -> isize {
    let Some(window) = foreground() else {
        return 0;
    };
    if is_one_of(process_of(window), ours) {
        return 0;
    }
    window.0 as isize
}

fn is_one_of(process: Option<u32>, ours: &[u32]) -> bool {
    process.is_some_and(|pid| ours.contains(&pid))
}

pub fn target_at(handle: isize) -> Option<Target> {
    if handle == 0 {
        return None;
    }
    let window = HWND(handle as *mut std::ffi::c_void);
    is_alive(window).then(|| target_for(window))
}

pub fn target_for(window: HWND) -> Target {
    let thread =
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(window, None) };
    Target {
        window,
        focus: inner_focus(thread),
        focus_kept: false,
        thread,
    }
}

pub fn focused_inside(handle: isize) -> isize {
    if handle == 0 {
        return 0;
    }
    let window = HWND(handle as *mut std::ffi::c_void);
    let thread =
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(window, None) };
    if thread == 0 {
        return 0;
    }
    inner_focus(thread).map_or(0, |inner| inner.0 as isize)
}

pub fn target_keeping(handle: isize, kept: isize) -> Option<Target> {
    let mut target = target_at(handle)?;
    let kept = (kept != 0).then_some(HWND(kept as *mut std::ffi::c_void));
    let live = target.focus;
    target.focus = focus_to_restore(live, kept, |inner| lies_within(inner, target.window));
    target.focus_kept = live.is_none() && target.focus.is_some();
    Some(target)
}

fn focus_to_restore(
    live: Option<HWND>,
    kept: Option<HWND>,
    fits: impl FnOnce(HWND) -> bool,
) -> Option<HWND> {
    live.or_else(|| kept.filter(|inner| fits(*inner)))
}

fn lies_within(inner: HWND, window: HWND) -> bool {
    inner != window && is_alive(inner) && takes_keys(inner) && root_of(inner) == root_of(window)
}

fn takes_keys(window: HWND) -> bool {
    unsafe { windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(window) }.as_bool()
}

fn root_of(window: HWND) -> HWND {
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetAncestor(
            window,
            windows::Win32::UI::WindowsAndMessaging::GA_ROOT,
        )
    }
}

fn inner_focus(thread: u32) -> Option<HWND> {
    let mut info = GUITHREADINFO {
        cbSize: u32::try_from(std::mem::size_of::<GUITHREADINFO>()).ok()?,
        ..Default::default()
    };

    unsafe { GetGUIThreadInfo(thread, &mut info) }.ok()?;
    (!info.hwndFocus.is_invalid()).then_some(info.hwndFocus)
}

pub fn is_alive(window: HWND) -> bool {
    unsafe { IsWindow(Some(window)) }.as_bool()
}

pub fn bring_forward(window: HWND) -> bool {
    unsafe { SetForegroundWindow(window) }.as_bool()
}

pub fn clicks_activate(window: isize, activate: bool) {
    let window = HWND(window as *mut _);
    let style = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) };
    let wanted = without_activating(style, !activate);
    if wanted != style {
        unsafe { SetWindowLongPtrW(window, GWL_EXSTYLE, wanted) };
    }
}

pub fn show_quietly(window: isize, shown: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_TOPMOST, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SetWindowPos, ShowWindow,
    };
    let window = HWND(window as *mut _);
    if !shown {
        let _ = unsafe { ShowWindow(window, SW_HIDE) };
        return;
    }
    let _ = unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    let _ = unsafe {
        SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

fn without_activating(style: isize, on: bool) -> isize {
    let flag = WS_EX_NOACTIVATE.0 as isize;
    if on { style | flag } else { style & !flag }
}

pub fn pull_forward(window: HWND) -> bool {
    let _ = bring_forward(window);
    if foreground() == Some(window) {
        return true;
    }
    let Some(ahead) = foreground() else {
        return false;
    };
    if unsafe { windows::Win32::UI::WindowsAndMessaging::IsHungAppWindow(ahead) }.as_bool() {
        return false;
    }
    let thread =
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(ahead, None) };
    let Some(attached) = Attached::to(thread) else {
        return false;
    };
    let _ = bring_forward(window);
    let _ = attached.focus_on(window);
    drop(attached);
    foreground() == Some(window)
}

pub fn answers(window: HWND, patience_ms: u32) -> bool {
    let mut ignored = 0usize;

    let replied = unsafe {
        SendMessageTimeoutW(
            window,
            WM_NULL,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            patience_ms,
            Some(&mut ignored),
        )
    };
    replied.0 != 0
}

pub struct Attached {
    ours: u32,
    theirs: u32,
}

impl Attached {
    pub fn to(thread: u32) -> Option<Self> {
        let ours = unsafe { windows::Win32::System::Threading::GetCurrentThreadId() };
        if thread == 0 || thread == ours {
            return None;
        }

        unsafe { AttachThreadInput(ours, thread, true) }
            .as_bool()
            .then_some(Self {
                ours,
                theirs: thread,
            })
    }

    pub fn focus_on(&self, window: HWND) -> bool {
        let _ = unsafe { SetFocus(Some(window)) };
        self.focused() == Some(window)
    }

    pub fn focused(&self) -> Option<HWND> {
        let window = unsafe { GetFocus() };
        (!window.is_invalid()).then_some(window)
    }
}

impl Drop for Attached {
    fn drop(&mut self) {
        let _ = unsafe { AttachThreadInput(self.ours, self.theirs, false) };
    }
}

pub fn integrity_of(pid: u32) -> Option<u32> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut token = windows::Win32::Foundation::HANDLE::default();

    let opened = unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) };

    let _ = unsafe { CloseHandle(process) };
    opened.ok()?;
    let level = level_of(token);

    let _ = unsafe { CloseHandle(token) };
    level
}

fn level_of(token: windows::Win32::Foundation::HANDLE) -> Option<u32> {
    let mut size = 0u32;

    let _ = unsafe { GetTokenInformation(token, TokenIntegrityLevel, None, 0, &mut size) };
    if size == 0 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];

    unsafe {
        GetTokenInformation(
            token,
            TokenIntegrityLevel,
            Some(buffer.as_mut_ptr().cast()),
            size,
            &mut size,
        )
    }
    .ok()?;
    let label = buffer.as_ptr().cast::<TOKEN_MANDATORY_LABEL>();

    let sid = unsafe { (*label).Label.Sid };

    let count = unsafe { windows::Win32::Security::GetSidSubAuthorityCount(sid) };
    if count.is_null() {
        return None;
    }

    let last = unsafe { u32::from(*count) }.checked_sub(1)?;

    let authority = unsafe { windows::Win32::Security::GetSidSubAuthority(sid, last) };

    Some(unsafe { *authority })
}

pub fn out_of_reach(target: HWND) -> bool {
    let Some(theirs) = process_of(target).and_then(integrity_of) else {
        return false;
    };
    let Some(ours) = integrity_of(std::process::id()) else {
        return false;
    };
    theirs > ours
}

#[cfg(test)]
#[path = "frontmost_test.rs"]
mod tests;
