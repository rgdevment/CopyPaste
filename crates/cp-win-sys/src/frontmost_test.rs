use super::*;

#[test]
fn this_process_has_an_integrity_level() {
    assert!(integrity_of(std::process::id()).is_some());
}

#[test]
fn a_process_that_does_not_exist_has_no_level() {
    assert_eq!(integrity_of(0), None);
}

#[test]
fn nothing_ahead_is_no_target() {
    assert_eq!(target_at(0), None);
}

#[test]
fn a_handle_that_is_no_longer_a_window_is_no_target() {
    assert_eq!(target_at(isize::MAX), None);
}

#[test]
fn what_is_ahead_can_be_picked_up_again_by_its_handle() {
    let handle = ahead();
    if handle == 0 {
        return;
    }
    let target = target_at(handle).expect("la ventana de delante sigue viva");
    assert_eq!(target.window.0 as isize, handle);
}

#[test]
fn a_window_of_our_own_is_never_what_is_ahead() {
    let handle = ahead();
    if handle == 0 {
        return;
    }
    let window = target_at(handle).expect("viva").window;
    assert_ne!(process_of(window), Some(std::process::id()));
}

#[test]
fn we_are_never_out_of_our_own_reach() {
    let Some(window) = foreground() else {
        return;
    };
    if process_of(window) == Some(std::process::id()) {
        assert!(!out_of_reach(window));
    }
}

#[test]
fn an_invalid_window_is_not_alive() {
    assert!(!is_alive(HWND::default()));
}

#[test]
fn attaching_to_our_own_thread_is_refused() {
    let ours = unsafe { windows::Win32::System::Threading::GetCurrentThreadId() };
    assert!(Attached::to(ours).is_none());
    assert!(Attached::to(0).is_none());
}

#[test]
fn neither_the_panel_nor_its_host_is_ever_where_a_paste_goes() {
    assert!(is_one_of(Some(10), &[10, 20]));
    assert!(
        is_one_of(Some(20), &[10, 20]),
        "the settings window of the host is ours too"
    );
    assert!(!is_one_of(Some(30), &[10, 20]));
    assert!(!is_one_of(None, &[10, 20]));
}

#[test]
fn a_window_that_is_gone_is_never_pulled_forward() {
    assert!(!pull_forward(HWND(std::ptr::null_mut())));
}

#[test]
fn without_activating_sets_and_clears_only_its_own_flag() {
    let flag = WS_EX_NOACTIVATE.0 as isize;
    let other = 0x0000_0008_isize;
    assert_eq!(without_activating(other, true), other | flag);
    assert_eq!(without_activating(other | flag, false), other);
    assert_eq!(without_activating(other | flag, true), other | flag);
    assert_eq!(without_activating(other, false), other);
    assert_eq!(without_activating(0, true), flag);
}

fn ex_style(window: isize) -> isize {
    unsafe { GetWindowLongPtrW(HWND(window as *mut _), GWL_EXSTYLE) }
}

fn noactivate() -> isize {
    WS_EX_NOACTIVATE.0 as isize
}

#[test]
fn a_window_that_must_not_activate_on_click_gets_the_flag() {
    let edit = crate::window::EditWindow::open("no activate").expect("a window to restyle");
    let window = edit.window().0 as isize;
    clicks_activate(window, false);
    assert_ne!(ex_style(window) & noactivate(), 0);
}

#[test]
fn a_window_that_activates_on_click_loses_the_flag() {
    let edit = crate::window::EditWindow::open("activate").expect("a window to restyle");
    let window = edit.window().0 as isize;
    clicks_activate(window, false);
    clicks_activate(window, true);
    assert_eq!(ex_style(window) & noactivate(), 0);
}

#[test]
fn asking_for_the_same_click_behavior_twice_changes_nothing() {
    let edit = crate::window::EditWindow::open("twice").expect("a window to restyle");
    let window = edit.window().0 as isize;
    clicks_activate(window, false);
    let once = ex_style(window);
    clicks_activate(window, false);
    assert_eq!(ex_style(window), once);
    clicks_activate(window, true);
    let off = ex_style(window);
    clicks_activate(window, true);
    assert_eq!(ex_style(window), off);
}

#[test]
fn the_other_extended_styles_survive_the_click_behavior() {
    let edit = crate::window::EditWindow::open("others").expect("a window to restyle");
    let window = edit.window().0 as isize;
    clicks_activate(window, true);
    let before = ex_style(window);
    clicks_activate(window, false);
    assert_eq!(ex_style(window) & !noactivate(), before & !noactivate());
    clicks_activate(window, true);
    assert_eq!(ex_style(window), before);
}

fn visible(window: isize) -> bool {
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(HWND(window as *mut _)).as_bool()
    }
}

#[test]
fn hiding_quietly_makes_the_window_invisible_and_showing_it_brings_it_back_on_top() {
    let edit = crate::window::EditWindow::open("quietly").expect("a window to show");
    let window = edit.window().0 as isize;
    show_quietly(window, true);
    assert!(visible(window));
    assert_ne!(
        ex_style(window) & windows::Win32::UI::WindowsAndMessaging::WS_EX_TOPMOST.0 as isize,
        0
    );
    show_quietly(window, false);
    assert!(!visible(window));
    show_quietly(window, true);
    assert!(visible(window));
}

fn fake(handle: usize) -> HWND {
    HWND(handle as *mut std::ffi::c_void)
}

#[test]
fn the_live_focus_wins_over_the_one_kept_even_if_the_kept_one_fits() {
    assert_eq!(
        focus_to_restore(Some(fake(1)), Some(fake(2)), |_| true),
        Some(fake(1))
    );
}

#[test]
fn without_a_live_focus_the_kept_one_is_used_when_it_fits() {
    assert_eq!(
        focus_to_restore(None, Some(fake(2)), |_| true),
        Some(fake(2))
    );
}

#[test]
fn a_kept_focus_that_does_not_fit_is_dropped() {
    assert_eq!(focus_to_restore(None, Some(fake(2)), |_| false), None);
}

#[test]
fn nothing_kept_and_nothing_live_leaves_no_focus() {
    assert_eq!(focus_to_restore(None, None, |_| true), None);
}

#[test]
fn a_live_focus_is_never_checked_against_the_window() {
    let mut asked = false;
    let _ = focus_to_restore(Some(fake(1)), Some(fake(2)), |_| {
        asked = true;
        true
    });
    assert!(!asked);
}

#[test]
fn nothing_ahead_is_no_target_even_with_a_kept_focus() {
    assert_eq!(target_keeping(0, 5).map(|t| t.window), None);
}

#[test]
fn a_handle_that_is_no_longer_a_window_is_no_target_even_with_a_kept_focus() {
    assert_eq!(target_keeping(isize::MAX, 5).map(|t| t.window), None);
}

#[test]
fn a_kept_focus_that_is_gone_falls_back_to_the_live_one() {
    let handle = ahead();
    if handle == 0 {
        return;
    }
    let live = target_at(handle).map(|t| t.focus);
    let kept = target_keeping(handle, isize::MAX).map(|t| t.focus);
    assert_eq!(kept, live);
}

#[test]
fn a_window_never_lies_within_itself() {
    let edit = crate::window::EditWindow::open("within itself").expect("a window");
    assert!(!lies_within(edit.window(), edit.window()));
}

#[test]
fn a_dead_window_never_lies_within_a_live_one() {
    let edit = crate::window::EditWindow::open("within dead").expect("a window");
    assert!(!lies_within(fake(usize::MAX), edit.window()));
}

#[test]
fn nothing_ahead_has_no_focus_inside() {
    assert_eq!(focused_inside(0), 0);
}

#[test]
fn a_handle_that_is_no_longer_a_window_has_no_focus_inside() {
    assert_eq!(focused_inside(isize::MAX), 0);
}

fn hidden_pair() -> (HWND, HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, WINDOW_EX_STYLE, WS_CHILD, WS_OVERLAPPED,
    };
    use windows::core::w;
    let parent = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("parent"),
            WS_OVERLAPPED,
            0,
            0,
            10,
            10,
            None,
            None,
            None,
            None,
        )
    }
    .expect("a hidden parent");
    let child = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("child"),
            WS_CHILD,
            0,
            0,
            5,
            5,
            Some(parent),
            None,
            None,
            None,
        )
    }
    .expect("a hidden child");
    (parent, child)
}

fn destroy_pair(parent: HWND, child: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
    unsafe { DestroyWindow(child) }.expect("child destroyed");
    unsafe { DestroyWindow(parent) }.expect("parent destroyed");
}

#[test]
fn a_hidden_but_enabled_child_lies_within_its_parent_and_takes_keys() {
    let (parent, child) = hidden_pair();
    let inside = lies_within(child, parent);
    let keys = takes_keys(child);
    destroy_pair(parent, child);
    assert!(inside);
    assert!(keys);
}

#[test]
fn a_disabled_child_does_not_lie_within_its_parent_nor_take_keys() {
    let (parent, child) = hidden_pair();
    let _ = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow(child, false) };
    let inside = lies_within(child, parent);
    let keys = takes_keys(child);
    destroy_pair(parent, child);
    assert!(!inside);
    assert!(!keys);
}

#[test]
fn a_kept_focus_that_is_gone_is_not_marked_as_kept() {
    let handle = ahead();
    if handle == 0 {
        return;
    }
    let target = target_keeping(handle, isize::MAX).expect("viva");
    assert!(!target.focus_kept);
}

#[test]
fn picking_a_window_up_never_marks_its_focus_as_kept() {
    let handle = ahead();
    if handle == 0 {
        return;
    }
    let target = target_at(handle).expect("viva");
    assert!(!target.focus_kept);
    assert!(!target_for(target.window).focus_kept);
}
