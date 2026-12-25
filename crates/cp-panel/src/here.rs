use cp_core::capture::Captured;
use cp_core::item::Item;
use cp_core::paste::Failure;
use cp_core::paste_as::Content;
use raw_window_handle::RawWindowHandle;
use std::path::{Path, PathBuf};

pub use platform::{
    BUBBLE_DRESSED_FIRST, BUBBLE_FILLS_WINDOW, BUBBLE_MADE_EARLY, BUBBLE_TAKES_KEYS, Dragged,
    FILE_LISTS, KEEPS_PRIVATE, LINGERS, Listening, THUMBNAILS_FILES, WATCHES_SCREENSHOTS, Watching,
    activated, ahead_now, booted_at, bubble_born, bubble_corner, bubble_grounded, bubble_on_screen,
    bubble_ordered, capture_insisting, capture_private, clicks_activate, clipboard_now,
    clock_hours, content_of, copied_from, double_click, drag_out, dress, files_in, forward, front,
    front_now, ground, hand_back, holds_front, host, in_front, is_screen_capture, keep_awake,
    kept_at, keys_with_another_of_ours, kind_of_files, left_in_the_cloud, marked_late_since,
    media_of, narrowed, ocr_available, on_foreground, open_link, open_path, ours_up_front,
    paste_into, pointer, read_stuck, rebuilds_whole, screen_of, sequence, still_open,
    system_is_light, system_wants_contrast, tell_the_stuck_read, text_in, thumb_of_file, tie,
    to_clipboard, towards, unreadable, utc_offset_at, watch_start, worn_sequence,
};

#[cfg(test)]
pub use apart::{data_dir, lives, room, screenshots_folder, thumbs_dir};
#[cfg(not(test))]
pub use platform::{data_dir, lives, screenshots_folder, thumbs_dir};

pub use platform::{PLACES_IN_POINTS, room_around};

#[cfg(not(test))]
pub fn room() -> PathBuf {
    std::env::temp_dir()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointer {
    pub at: (f64, f64),
    pub area: crate::placing::Area,
    pub physical: bool,
    pub scale: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landed {
    Nothing,
    Short { placed: usize, wanted: usize },
    Whole,
}

#[cfg(target_os = "windows")]
fn kept_inside(kept: (isize, isize), ahead: isize) -> isize {
    let (window, inner) = kept;
    if ahead != 0 && window == ahead {
        inner
    } else {
        0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sent {
    Nobody,
    Done,
    Degraded(Failure),
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use cp_win_sys::clipboard::Clipboard;
    use std::time::Duration;

    const STUCK_FOLLOWED: Duration = Duration::from_secs(60);

    pub const FILE_LISTS: &[&str] = &["CF_HDROP"];
    pub use cp_core::thumbnail::THUMBNAILS_FILES;
    pub use cp_core::watching::Watching;
    pub fn watch_start(on_fresh: impl FnMut() + Send + 'static) -> Watching {
        cp_win::watching::every(cp_core::watching::EVERY, on_fresh)
    }

    pub fn sequence() -> Option<i64> {
        cp_win_sys::clipboard::sequence()
    }

    pub fn clipboard_now() -> Option<i64> {
        sequence()
    }

    pub fn front() -> isize {
        cp_win_sys::frontmost::foreground().map_or(0, |window| window.0 as isize)
    }

    pub fn screen_of(handle: RawWindowHandle) -> Option<super::Pointer> {
        let RawWindowHandle::Win32(win32) = handle else {
            return None;
        };
        let spot = cp_win_sys::pointer::spot_of(win32.hwnd.get())?;
        Some(super::Pointer {
            at: (f64::from(spot.x), f64::from(spot.y)),
            area: crate::placing::Area {
                left: f64::from(spot.left),
                top: f64::from(spot.top),
                right: f64::from(spot.right),
                bottom: f64::from(spot.bottom),
            },
            physical: true,
            scale: spot.scale,
        })
    }

    pub fn room_around(handle: RawWindowHandle) -> Option<crate::placing::Area> {
        screen_of(handle).map(|screen| screen.area)
    }

    pub const PLACES_IN_POINTS: bool = false;

    pub fn holds_front(handle: RawWindowHandle) -> bool {
        let RawWindowHandle::Win32(win32) = handle else {
            return true;
        };
        cp_win_sys::frontmost::target_at(win32.hwnd.get())
            .is_some_and(|ours| cp_win_sys::frontmost::foreground() == Some(ours.window))
    }

    pub fn worn_sequence() -> Option<i64> {
        let sequence = cp_win_sys::clipboard::sequence()?;
        let ours = cp_win_sys::clipboard::holds(cp_win::restore::WORN);
        (ours && cp_win_sys::clipboard::sequence() == Some(sequence)).then_some(sequence)
    }

    pub fn rebuilds_whole(item: &Item) -> bool {
        cp_win::restore::rebuilt_whole(item)
    }

    pub type Listening = cp_win_sys::foreground::Listening;

    pub fn on_foreground(heard: impl Fn(isize) + 'static) -> Option<Listening> {
        cp_win_sys::foreground::listen(heard)
    }

    pub fn data_dir() -> Option<PathBuf> {
        cp_win_sys::paths::data_dir()
    }

    pub fn lives() -> Option<cp_core::elsewhere::Lives> {
        cp_win_sys::paths::lives()
    }

    pub fn thumbs_dir() -> Option<PathBuf> {
        cp_win_sys::paths::thumbs_dir()
    }

    pub fn unreadable() -> Option<cp_core::capture::Unreadable> {
        None
    }

    pub struct Awake;

    pub fn keep_awake() -> Awake {
        Awake
    }

    pub fn capture_insisting() -> Captured {
        cp_win::capture::capture_insisting(cp_win::capture::PATIENCE, cp_core::watch::RETRY)
    }

    pub fn tell_the_stuck_read() {
        let stuck = match cp_win::stuck::latest_now() {
            None => return,
            Some(cp_win::stuck::Latest::Answered { took, with, .. }) => {
                crate::note::note(&format!(
                    "the read that never came back answered just after we gave up, {} ms after it began, with {with}",
                    took.as_millis()
                ));
                return;
            }
            Some(cp_win::stuck::Latest::Running(stuck)) => stuck,
        };
        crate::note::note(&format!(
            "the read that never came back {}",
            cp_win::stuck::told_now(&stuck)
        ));
        std::thread::spawn(move || {
            let until = std::time::Instant::now() + STUCK_FOLLOWED;
            let answered = loop {
                let ended = cp_win::stuck::ended(stuck.id);
                if ended.is_some() || std::time::Instant::now() >= until {
                    break ended;
                }
                std::thread::sleep(Duration::from_millis(50));
            };
            crate::note::note(&match answered {
                Some((took, with)) => format!(
                    "the read that never came back answered {} ms after it began, with {with}",
                    took.as_millis()
                ),
                None => format!(
                    "the read that never came back still had not answered {} s after it began",
                    (stuck.in_all + STUCK_FOLLOWED).as_secs()
                ),
            });
        });
    }

    pub const KEEPS_PRIVATE: bool = true;

    pub const WATCHES_SCREENSHOTS: bool = false;

    pub fn screenshots_folder() -> Option<PathBuf> {
        None
    }

    pub fn is_screen_capture(_path: &Path) -> bool {
        false
    }

    pub fn capture_private() -> Captured {
        cp_win::capture::capture_private_insisting(cp_win::capture::PATIENCE, cp_core::watch::RETRY)
    }

    pub const LINGERS: bool = false;

    pub fn kept_at() -> Option<i64> {
        None
    }

    pub fn marked_late_since(_kept_at: i64, _stop: impl Fn() -> bool) -> cp_core::capture::Late {
        cp_core::capture::Late::Quiet
    }

    pub fn front_now() -> Option<(isize, u32)> {
        cp_win::private::front_now()
    }

    pub fn tie(front: Option<(isize, u32)>, owner: Option<u32>) -> Option<String> {
        cp_win::private::tie(front, owner)
    }

    pub fn still_open(window: &str) -> bool {
        cp_win::private::still_open(window)
    }

    pub fn in_front() -> Option<String> {
        cp_win_sys::source::in_front()
    }

    pub fn copied_from() -> Option<String> {
        cp_win_sys::source::copied_from()
    }

    pub fn open_path(path: &Path) -> bool {
        cp_win_sys::files::open(path)
    }

    pub fn open_link(url: &str) -> bool {
        cp_win_sys::files::open_link(url)
    }

    pub fn content_of<'a>(item: &'a Item, ocr: Option<&'a str>) -> Content<'a> {
        cp_win::content::content_of(item, ocr)
    }

    pub fn files_in(item: &Item) -> usize {
        cp_win::content::files_in(item)
    }

    pub fn narrowed(item: &Item, kept: &[String]) -> Item {
        cp_win::content::narrowed(item, kept)
    }

    pub fn kind_of_files(item: &Item) -> cp_core::kind::Kind {
        cp_win::capture::kind_of_files(&item.formats)
    }

    pub fn ocr_available() -> bool {
        cp_win_sys::ocr::is_available()
    }

    pub fn text_in(image: &[u8]) -> Result<Option<String>, cp_core::ocr_lines::Unread> {
        cp_win_sys::ocr::text_in(image)
    }

    pub fn thumb_of_file(path: &Path, side: i32) -> Option<Vec<u8>> {
        let dib = cp_win_sys::thumbnail::dib_of_file(path, side)?;
        cp_core::dib::to_png(&dib)
    }

    pub fn left_in_the_cloud(_path: &Path) -> bool {
        false
    }

    pub fn utc_offset_at(millis: i64) -> i64 {
        cp_win_sys::clock::utc_offset_at(millis)
    }

    pub fn clock_hours() -> cp_core::hours::Hours {
        cp_win_sys::clock::hours()
    }

    pub fn booted_at() -> Option<i64> {
        cp_win_sys::clock::booted_at()
    }

    pub fn towards(ahead: isize) -> crate::landing::Towards {
        cp_win_sys::source::described(ahead).map_or(
            crate::landing::Towards::Elsewhere,
            |(process, class)| {
                let hosts = cp_win_sys::source::hosts_a_pseudoconsole(ahead);
                crate::landing::towards_of(&process, &class, hosts)
            },
        )
    }

    fn ready_to_land(item: &Item, landing: &crate::landing::Landing) -> cp_win::restore::Ready {
        let mut ready = cp_win::restore::ready_in(item, &crate::copies::pasted(landing.private));
        match landing.offer() {
            crate::landing::Offer::Files(paths) => ready.offer_files(&paths),
            crate::landing::Offer::Text(text) => ready.offer_text(&text),
            crate::landing::Offer::Nothing => {}
        }
        if landing.private {
            ready.kept_out_of_history();
        }
        if landing.only_over.is_some() {
            ready.unrecorded();
        }
        ready
    }

    pub fn to_clipboard(
        item: &Item,
        landing: &crate::landing::Landing,
        starting: impl FnOnce(),
        ours: impl FnOnce(),
        abandon: impl FnOnce(),
    ) -> Landed {
        let ready = ready_to_land(item, landing);
        starting();
        let Some(clipboard) = Clipboard::to_write() else {
            ours();
            return Landed::Nothing;
        };
        if let Some(over) = landing.only_over
            && cp_win_sys::clipboard::sequence() != Some(over)
        {
            drop(clipboard);
            abandon();
            return Landed::Nothing;
        }
        let landed = match cp_win::restore::place(&clipboard, &ready) {
            cp_win::restore::Restored::Written {
                formats,
                incomplete: true,
            } => {
                let (placed, wanted) = ready.fitted(formats);
                Landed::Short { placed, wanted }
            }
            cp_win::restore::Restored::Written { .. } => Landed::Whole,
            _ => Landed::Nothing,
        };
        drop(clipboard);
        ours();
        landed
    }

    pub fn read_stuck() -> bool {
        cp_win_sys::clipboard::read_stuck_for().is_some()
    }

    pub fn media_of(path: &Path) -> Vec<(&'static str, String)> {
        crate::media::said_of(
            cp_win_sys::media::info_for(path).map(|one| crate::media::Facts {
                duration: one.duration,
                width: one.width,
                height: one.height,
            }),
        )
    }

    pub fn system_is_light() -> bool {
        if system_wants_contrast() {
            return cp_win_sys::contrast::window_is_light();
        }
        cp_win_sys::theme::wants_light().unwrap_or(false)
    }

    pub fn system_wants_contrast() -> bool {
        cp_win_sys::contrast::wants_contrast().unwrap_or(false)
    }

    pub fn host() -> u32 {
        let ours = std::process::id();
        cp_win_sys::source::parent_of(ours).unwrap_or(ours)
    }

    static FOCUS_KEPT: std::sync::Mutex<(isize, isize)> = std::sync::Mutex::new((0, 0));

    pub fn ahead_now(host: u32) -> isize {
        let ahead = cp_win_sys::frontmost::ahead_besides(&[std::process::id(), host]);
        if ahead != 0 {
            let inner = cp_win_sys::frontmost::focused_inside(ahead);
            if let Ok(mut kept) = FOCUS_KEPT.lock() {
                *kept = (ahead, inner);
            }
        }
        ahead
    }

    fn focus_kept_for(ahead: isize) -> isize {
        FOCUS_KEPT
            .lock()
            .map_or(0, |kept| super::kept_inside(*kept, ahead))
    }

    pub fn ours_up_front() -> Option<bool> {
        cp_win_sys::frontmost::foreground().map(cp_win_sys::frontmost::process_of_is_ours)
    }

    const BADGE: &[u8] = include_bytes!("../../../app/src-tauri/icons/small.ico");

    pub fn dress(handle: RawWindowHandle, wanted: &str, light: bool) {
        let RawWindowHandle::Win32(win32) = handle else {
            return;
        };
        let backdrop = cp_win_sys::backdrop::Backdrop::from_name(wanted)
            .unwrap_or(cp_win_sys::backdrop::Backdrop::Mica);
        cp_win_sys::backdrop::apply(win32.hwnd.get(), backdrop, !light);
        cp_win_sys::badge::wear(win32.hwnd.get(), BADGE);
    }

    pub fn forward(handle: RawWindowHandle) {
        let RawWindowHandle::Win32(win32) = handle else {
            return;
        };
        let Some(target) = cp_win_sys::frontmost::target_at(win32.hwnd.get()) else {
            return;
        };
        if !cp_win_sys::frontmost::pull_forward(target.window) {
            crate::note::note(
                "Windows would not bring our window forward, so its keys stay behind",
            );
        }
    }

    pub use cp_win_sys::dragging::Dragged;

    pub fn drag_out(handle: RawWindowHandle, paths: &[&Path]) -> Dragged {
        let RawWindowHandle::Win32(win32) = handle else {
            return Dragged::Elsewhere;
        };
        cp_win_sys::dragging::from_window(win32.hwnd.get(), paths)
    }

    pub fn paste_into(ahead: isize, hide: impl FnOnce(), finished: impl FnOnce(Sent) + 'static) {
        let Some(target) = cp_win_sys::frontmost::target_keeping(ahead, focus_kept_for(ahead))
        else {
            return finished(Sent::Nobody);
        };
        match cp_win::paste::Pasting::start(target, hide) {
            Ok(mut pasting) => keep_pasting(move || pasting.advance(), finished, Duration::ZERO),
            Err(outcome) => finished(sent_of(outcome)),
        }
    }

    pub fn keep_pasting(
        mut advance: impl FnMut() -> cp_win::paste::Advance + 'static,
        finished: impl FnOnce(Sent) + 'static,
        after: Duration,
    ) {
        slint::Timer::single_shot(after, move || match advance() {
            cp_win::paste::Advance::Done(outcome) => finished(sent_of(outcome)),
            cp_win::paste::Advance::After(next) => keep_pasting(advance, finished, next),
        });
    }

    pub fn sent_of(outcome: cp_win::paste::Outcome) -> Sent {
        match outcome {
            cp_win::paste::Outcome::Sent { .. } => Sent::Done,
            cp_win::paste::Outcome::Degraded(why) => Sent::Degraded(why),
        }
    }

    pub fn activated() -> bool {
        ours_up_front() == Some(true)
    }

    pub fn hand_back(ahead: isize) {
        if let Some(target) = cp_win_sys::frontmost::target_at(ahead) {
            cp_win_sys::frontmost::bring_forward(target.window);
        }
    }

    pub fn ground(_handle: RawWindowHandle) {}

    pub fn double_click() -> Duration {
        Duration::from_millis(u64::from(cp_win_sys::pointer::double_click_ms()))
    }

    pub fn clicks_activate(handle: RawWindowHandle, activate: bool) {
        if let RawWindowHandle::Win32(win32) = handle {
            cp_win_sys::frontmost::clicks_activate(win32.hwnd.get(), activate);
        }
    }

    pub fn bubble_born(handle: RawWindowHandle, _corner: f32) {
        clicks_activate(handle, false);
    }

    pub fn bubble_corner(_handle: RawWindowHandle, _corner: f32) {}

    pub fn bubble_ordered(
        handle: RawWindowHandle,
        _panel: Option<RawWindowHandle>,
        shown: bool,
    ) -> bool {
        let RawWindowHandle::Win32(win32) = handle else {
            return false;
        };
        cp_win_sys::frontmost::show_quietly(win32.hwnd.get(), shown);
        true
    }

    pub fn bubble_grounded(_handle: RawWindowHandle) {}

    pub fn bubble_on_screen(_handle: RawWindowHandle) -> Option<bool> {
        None
    }

    pub const BUBBLE_TAKES_KEYS: bool = false;

    pub const BUBBLE_FILLS_WINDOW: bool = false;

    pub const BUBBLE_MADE_EARLY: bool = false;

    pub const BUBBLE_DRESSED_FIRST: bool = false;

    pub fn keys_with_another_of_ours(_handle: RawWindowHandle) -> bool {
        false
    }

    pub fn pointer() -> Option<super::Pointer> {
        let spot = cp_win_sys::pointer::spot()?;
        Some(super::Pointer {
            at: (f64::from(spot.x), f64::from(spot.y)),
            area: crate::placing::Area {
                left: f64::from(spot.left),
                top: f64::from(spot.top),
                right: f64::from(spot.right),
                bottom: f64::from(spot.bottom),
            },
            physical: true,
            scale: spot.scale,
        })
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use cp_core::destination::Destination;
    use cp_mac_sys::pasteboard::Pasteboard;
    use std::time::Duration;

    pub const FILE_LISTS: &[&str] = &["public.file-url"];
    pub use cp_core::thumbnail::THUMBNAILS_FILES;
    pub use cp_core::watching::Watching;
    pub fn watch_start(on_fresh: impl FnMut() + Send + 'static) -> Watching {
        cp_mac::watching::every(cp_core::watching::EVERY, on_fresh)
    }

    pub fn sequence() -> Option<i64> {
        None
    }

    pub fn clipboard_now() -> Option<i64> {
        Some(cp_mac_sys::pasteboard::change_count_from_any_thread())
    }

    pub fn front() -> isize {
        0
    }

    pub fn holds_front(_handle: RawWindowHandle) -> bool {
        true
    }

    pub fn screen_of(_handle: RawWindowHandle) -> Option<super::Pointer> {
        None
    }

    pub fn room_around(handle: RawWindowHandle) -> Option<crate::placing::Area> {
        let RawWindowHandle::AppKit(appkit) = handle else {
            return None;
        };
        let spot = cp_mac_sys::pointer::spot_of(appkit.ns_view)?;
        Some(crate::placing::Area {
            left: spot.left,
            top: spot.top,
            right: spot.right,
            bottom: spot.bottom,
        })
    }

    pub const PLACES_IN_POINTS: bool = true;

    pub fn worn_sequence() -> Option<i64> {
        None
    }

    pub fn rebuilds_whole(_item: &Item) -> bool {
        false
    }

    pub struct Listening;

    pub fn on_foreground(_heard: impl Fn(isize) + 'static) -> Option<Listening> {
        None
    }

    pub fn data_dir() -> Option<PathBuf> {
        cp_mac_sys::paths::data_dir()
    }

    pub fn lives() -> Option<cp_core::elsewhere::Lives> {
        cp_mac_sys::paths::lives()
    }

    pub fn thumbs_dir() -> Option<PathBuf> {
        cp_mac_sys::paths::thumbs_dir()
    }

    pub fn unreadable() -> Option<cp_core::capture::Unreadable> {
        cp_mac::capture::unreadable()
    }

    pub fn keep_awake() -> cp_mac_sys::awake::Awake {
        cp_mac_sys::awake::keep_awake("copypaste panel watching the clipboard")
    }

    pub fn tell_the_stuck_read() {}

    pub fn capture_insisting() -> Captured {
        let finished = cp_mac::capture::capture_once_written(
            cp_mac::capture::PATIENCE,
            cp_core::watch::RETRY,
            cp_core::capture::MID_WRITE,
        );
        if finished.rereads > 0 {
            let ended = match &finished.captured {
                Captured::Kept(_) | Captured::Private(..) | Captured::Refused(_) => "it was whole",
                Captured::Superseded => "a newer copy came first",
                _ => "it never filled in",
            };
            crate::note::note(&format!(
                "the clipboard was read {} more times over {} ms while it was written, and {ended}",
                finished.rereads,
                finished.waited.as_millis()
            ));
        }
        finished.captured
    }

    pub const KEEPS_PRIVATE: bool = false;

    pub const WATCHES_SCREENSHOTS: bool = true;

    pub fn screenshots_folder() -> Option<PathBuf> {
        cp_mac_sys::screenshots::folder()
    }

    pub fn is_screen_capture(path: &Path) -> bool {
        cp_mac_sys::screenshots::is_screen_capture(path)
    }

    pub fn capture_private() -> Captured {
        Captured::Nothing
    }

    pub const LINGERS: bool = true;

    pub fn kept_at() -> Option<i64> {
        cp_mac::capture::kept_at()
    }

    pub fn marked_late_since(kept_at: i64, stop: impl Fn() -> bool) -> cp_core::capture::Late {
        cp_mac::capture::marked_late_since(kept_at, stop)
    }

    pub fn front_now() -> Option<(isize, u32)> {
        None
    }

    pub fn tie(_front: Option<(isize, u32)>, _owner: Option<u32>) -> Option<String> {
        None
    }

    pub fn still_open(_window: &str) -> bool {
        false
    }

    pub fn in_front() -> Option<String> {
        cp_mac_sys::frontmost::in_front()
    }

    pub fn copied_from() -> Option<String> {
        in_front()
    }

    pub fn open_path(path: &Path) -> bool {
        cp_mac_sys::files::open(path)
    }

    pub fn open_link(url: &str) -> bool {
        cp_mac_sys::files::open_link(url)
    }

    pub fn content_of<'a>(item: &'a Item, ocr: Option<&'a str>) -> Content<'a> {
        cp_mac::content::content_of(item, ocr)
    }

    pub fn files_in(item: &Item) -> usize {
        cp_mac::content::files_in(item)
    }

    pub fn narrowed(item: &Item, kept: &[String]) -> Item {
        cp_mac::content::narrowed(item, kept)
    }

    pub fn kind_of_files(item: &Item) -> cp_core::kind::Kind {
        cp_mac::capture::kind_of_files(&item.formats)
    }

    pub fn ocr_available() -> bool {
        true
    }

    pub fn text_in(image: &[u8]) -> Result<Option<String>, cp_core::ocr_lines::Unread> {
        cp_mac_sys::ocr::searchable_text(image)
    }

    pub fn thumb_of_file(_path: &Path, _side: i32) -> Option<Vec<u8>> {
        None
    }

    // SF_DATALESS: iCloud holds the bytes, and reading them would download the file
    const DATALESS: u32 = 0x4000_0000;

    pub fn dataless(flags: u32) -> bool {
        flags & DATALESS != 0
    }

    pub fn left_in_the_cloud(path: &Path) -> bool {
        use std::os::macos::fs::MetadataExt;
        std::fs::metadata(path).is_ok_and(|meta| dataless(meta.st_flags()))
    }

    pub fn utc_offset_at(millis: i64) -> i64 {
        cp_mac_sys::clock::utc_offset_at(millis)
    }

    pub fn clock_hours() -> cp_core::hours::Hours {
        cp_mac_sys::clock::hours()
    }

    pub fn booted_at() -> Option<i64> {
        cp_mac_sys::clock::booted_at()
    }

    pub fn towards(ahead: isize) -> crate::landing::Towards {
        let Ok(pid) = i32::try_from(ahead) else {
            return crate::landing::Towards::Elsewhere;
        };
        if pid <= 0 {
            return crate::landing::Towards::Elsewhere;
        }
        let bundle = cp_mac_sys::frontmost::bundle_of(pid);
        let hosts = cp_mac_sys::processes::hosts_a_terminal(pid);
        crate::landing::towards_by_bundle(bundle.as_deref(), hosts)
    }

    pub fn to_clipboard(
        item: &Item,
        landing: &crate::landing::Landing,
        starting: impl FnOnce(),
        ours: impl FnOnce(),
        _abandon: impl FnOnce(),
    ) -> Landed {
        let offered = match landing.offer() {
            crate::landing::Offer::Text(text) => Some(text),
            _ => None,
        };
        let pb = Pasteboard::general_from_any_thread();
        starting();
        let landed = match cp_mac::restore::to_pasteboard_offering(
            &pb,
            item,
            offered.as_deref(),
            landing.private,
        ) {
            cp_mac::restore::Restored::Written { formats, wanted } if formats < wanted => {
                Landed::Short {
                    placed: formats,
                    wanted,
                }
            }
            cp_mac::restore::Restored::Written { .. } => Landed::Whole,
            _ => Landed::Nothing,
        };
        ours();
        landed
    }

    pub fn read_stuck() -> bool {
        false
    }

    pub fn media_of(path: &Path) -> Vec<(&'static str, String)> {
        crate::media::said_of(
            cp_mac_sys::media::info_for(path).map(|one| crate::media::Facts {
                duration: one.duration,
                width: one.width,
                height: one.height,
            }),
        )
    }

    pub fn system_is_light() -> bool {
        cp_mac_sys::theme::wants_light().unwrap_or(false)
    }

    pub fn system_wants_contrast() -> bool {
        false
    }

    pub fn host() -> u32 {
        std::os::unix::process::parent_id()
    }

    pub fn ahead_now(host: u32) -> isize {
        let host = i32::try_from(host).unwrap_or(0);
        cp_mac_sys::frontmost::ahead_besides(&[cp_mac_sys::frontmost::our_pid(), host]) as isize
    }

    pub fn activated() -> bool {
        cp_mac_sys::frontmost::is_ours_in_front()
    }

    pub fn hand_back(ahead: isize) {
        if let Ok(pid) = i32::try_from(ahead) {
            cp_mac_sys::frontmost::bring_to_front(pid);
        }
    }

    pub fn ours_up_front() -> Option<bool> {
        cp_mac_sys::activation::is_ours_up_front()
    }

    pub fn dress(_handle: RawWindowHandle, _wanted: &str, _light: bool) {}

    pub fn forward(handle: RawWindowHandle) {
        let RawWindowHandle::AppKit(appkit) = handle else {
            return;
        };
        if !cp_mac_sys::floating::keys_without_activating(appkit.ns_view) {
            cp_mac_sys::frontmost::bring_to_front(cp_mac_sys::frontmost::our_pid());
        }
    }

    pub use cp_mac_sys::dragging::Dragged;

    pub fn drag_out(handle: RawWindowHandle, paths: &[&Path]) -> Dragged {
        let RawWindowHandle::AppKit(appkit) = handle else {
            return Dragged::Elsewhere;
        };
        cp_mac_sys::dragging::from_view(appkit.ns_view, paths)
    }

    pub fn paste_into(ahead: isize, hide: impl FnOnce(), finished: impl FnOnce(Sent) + 'static) {
        let Ok(pid) = i32::try_from(ahead) else {
            return finished(Sent::Nobody);
        };
        if pid == 0 || !cp_mac_sys::frontmost::is_alive(pid) {
            return finished(Sent::Nobody);
        }
        let target = Destination {
            pid,
            bundle_id: None,
        };
        let Some(paster) = cp_mac::paste::Paster::new() else {
            hide();
            return finished(Sent::Degraded(Failure::SendDenied));
        };
        let route = cp_mac::paste::route_of(&cp_mac_sys::permissions::Readiness::probe());
        match paster.start_via(route, target, hide) {
            Ok(mut pasting) => keep_pasting(
                move || paster.advance(&mut pasting),
                finished,
                Duration::ZERO,
            ),
            Err(outcome) => finished(sent_of(outcome)),
        }
    }

    pub fn keep_pasting(
        mut advance: impl FnMut() -> cp_mac::paste::Advance + 'static,
        finished: impl FnOnce(Sent) + 'static,
        after: Duration,
    ) {
        slint::Timer::single_shot(after, move || match advance() {
            cp_mac::paste::Advance::Done(outcome) => finished(sent_of(outcome)),
            cp_mac::paste::Advance::After(next) => keep_pasting(advance, finished, next),
        });
    }

    pub fn sent_of(outcome: cp_mac::paste::Outcome) -> Sent {
        match outcome {
            cp_mac::paste::Outcome::Sent { .. } => Sent::Done,
            cp_mac::paste::Outcome::Degraded(why) => Sent::Degraded(why),
        }
    }

    pub fn pointer() -> Option<super::Pointer> {
        let spot = cp_mac_sys::pointer::spot()?;
        Some(super::Pointer {
            at: (spot.x, spot.y),
            area: crate::placing::Area {
                left: spot.left,
                top: spot.top,
                right: spot.right,
                bottom: spot.bottom,
            },
            physical: false,
            scale: 1.0,
        })
    }

    pub fn ground(handle: RawWindowHandle) {
        if let RawWindowHandle::AppKit(appkit) = handle {
            cp_mac_sys::floating::grounded(appkit.ns_view);
        }
    }

    pub fn double_click() -> Duration {
        Duration::try_from_secs_f64(cp_mac_sys::pointer::double_click_interval())
            .unwrap_or(Duration::ZERO)
    }

    pub fn clicks_activate(handle: RawWindowHandle, activate: bool) {
        if let RawWindowHandle::AppKit(appkit) = handle {
            cp_mac_sys::floating::keyless(appkit.ns_view, !activate);
        }
    }

    pub fn bubble_born(handle: RawWindowHandle, corner: f32) {
        if let RawWindowHandle::AppKit(appkit) = handle
            && !cp_mac_sys::bubble::born(appkit.ns_view, f64::from(corner))
        {
            crate::note::note("the bubble stayed a window that could take the keys");
        }
    }

    pub fn bubble_corner(handle: RawWindowHandle, corner: f32) {
        if let RawWindowHandle::AppKit(appkit) = handle {
            cp_mac_sys::bubble::corner(appkit.ns_view, f64::from(corner));
        }
    }

    pub fn bubble_ordered(
        handle: RawWindowHandle,
        panel: Option<RawWindowHandle>,
        shown: bool,
    ) -> bool {
        let RawWindowHandle::AppKit(appkit) = handle else {
            return false;
        };
        let panel = panel.and_then(|panel| match panel {
            RawWindowHandle::AppKit(panel) => Some(panel.ns_view),
            _ => None,
        });
        cp_mac_sys::bubble::ordered(appkit.ns_view, panel, shown)
    }

    pub fn bubble_grounded(handle: RawWindowHandle) {
        if let RawWindowHandle::AppKit(appkit) = handle {
            cp_mac_sys::bubble::grounded(appkit.ns_view);
        }
    }

    pub fn bubble_on_screen(handle: RawWindowHandle) -> Option<bool> {
        let RawWindowHandle::AppKit(appkit) = handle else {
            return None;
        };
        cp_mac_sys::bubble::on_screen(appkit.ns_view)
    }

    pub const BUBBLE_TAKES_KEYS: bool = true;

    pub const BUBBLE_FILLS_WINDOW: bool = true;

    pub const BUBBLE_MADE_EARLY: bool = true;

    pub const BUBBLE_DRESSED_FIRST: bool = true;

    pub fn keys_with_another_of_ours(handle: RawWindowHandle) -> bool {
        let RawWindowHandle::AppKit(appkit) = handle else {
            return false;
        };
        cp_mac_sys::floating::keys_with_another_of_ours(appkit.ns_view)
    }
}

#[cfg(test)]
#[path = "here_apart_test.rs"]
mod apart;

#[cfg(test)]
#[path = "here_test.rs"]
mod tests;
