pub const BROWSERS: [&str; 5] = ["chrome", "msedge", "brave", "vivaldi", "opera"];

pub const SOURCE: &str = "Chromium internal source URL";

pub const LEFT_OUT: [&str; 2] = [SOURCE, "Chromium internal source RFH token"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub handle: isize,
    pub pid: u32,
    pub started: u64,
}

impl Window {
    pub fn said(self) -> String {
        format!("{}:{}:{}", self.handle, self.pid, self.started)
    }

    pub fn read(said: &str) -> Option<Self> {
        let mut parts = said.split(':');
        let window = Self {
            handle: parts.next()?.parse().ok()?,
            pid: parts.next()?.parse().ok()?,
            started: parts.next()?.parse().ok()?,
        };
        let sound =
            parts.next().is_none() && window.handle != 0 && window.pid != 0 && window.started != 0;
        sound.then_some(window)
    }
}

pub fn tied(
    front: Option<(isize, u32)>,
    owner: Option<u32>,
    started: impl Fn(u32) -> Option<u64>,
) -> Option<Window> {
    let (handle, pid) = front?;
    if handle == 0 || pid == 0 || owner != Some(pid) {
        return None;
    }
    Some(Window {
        handle,
        pid,
        started: started(pid)?,
    })
}

pub fn front_now() -> Option<(isize, u32)> {
    let window = cp_win_sys::frontmost::foreground_root()?;
    let pid = cp_win_sys::source::process_of(window)?;
    Some((window.0 as isize, pid))
}

pub fn tie(front: Option<(isize, u32)>, owner: Option<u32>) -> Option<String> {
    tied(front, owner, cp_win_sys::source::started_at).map(Window::said)
}

pub fn still_open(said: &str) -> bool {
    let Some(window) = Window::read(said) else {
        return false;
    };
    let handle = windows::Win32::Foundation::HWND(window.handle as *mut std::ffi::c_void);
    cp_win_sys::frontmost::is_alive(handle)
        && cp_win_sys::source::process_of(handle) == Some(window.pid)
        && cp_win_sys::source::started_at(window.pid) == Some(window.started)
}

pub fn browsed(owner: Option<&str>, source: Option<&[u8]>) -> bool {
    owner.is_some_and(is_a_browser) && source.is_some_and(from_a_page)
}

pub fn is_a_browser(owner: &str) -> bool {
    BROWSERS.iter().any(|one| owner.eq_ignore_ascii_case(one))
}

pub fn from_a_page(source: &[u8]) -> bool {
    let end = source
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(source.len());
    let Ok(said) = std::str::from_utf8(&source[..end]) else {
        return false;
    };
    if said.is_empty()
        || said
            .chars()
            .any(|one| one.is_whitespace() || one.is_control())
    {
        return false;
    }
    let Some(rest) = after_scheme(said) else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = host
        .rsplit_once(':')
        .filter(|(_, port)| port.chars().all(|one| one.is_ascii_digit()))
        .map_or(host, |(name, _)| name);
    !host.is_empty() && !host.starts_with('.')
}

fn after_scheme(said: &str) -> Option<&str> {
    ["https://", "http://"].iter().find_map(|scheme| {
        said.get(..scheme.len())
            .filter(|head| head.eq_ignore_ascii_case(scheme))
            .map(|_| &said[scheme.len()..])
    })
}

#[cfg(test)]
#[path = "private_test.rs"]
mod tests;
