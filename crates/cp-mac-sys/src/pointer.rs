use objc2::MainThreadOnly;
use objc2_app_kit::{NSBackingStoreType, NSEvent, NSScreen, NSView, NSWindow, NSWindowStyleMask};
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize};
use std::ffi::c_void;
use std::ptr::NonNull;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

pub fn double_click_interval() -> f64 {
    NSEvent::doubleClickInterval()
}

pub fn spot() -> Option<Spot> {
    let mtm = MainThreadMarker::new()?;
    let at = NSEvent::mouseLocation();
    let screens = NSScreen::screens(mtm);
    let primary = screens.firstObject()?.frame();
    let under = screens
        .iter()
        .find(|screen| holds(screen.frame(), at))
        .or_else(|| NSScreen::mainScreen(mtm))?;
    Some(flipped(at, under.visibleFrame(), primary.size.height))
}

pub fn spot_of(ns_view: NonNull<c_void>) -> Option<Spot> {
    let mtm = MainThreadMarker::new()?;
    let view: &NSView = unsafe { ns_view.cast::<NSView>().as_ref() };
    let screen = view.window()?.screen()?;
    let primary = NSScreen::screens(mtm).firstObject()?.frame();
    Some(flipped(
        NSEvent::mouseLocation(),
        screen.visibleFrame(),
        primary.size.height,
    ))
}

pub fn a_window_would_know_its_screen() -> Option<(Spot, Spot)> {
    let mtm = MainThreadMarker::new()?;
    let primary = NSScreen::screens(mtm).firstObject()?;
    let (frame, visible) = (primary.frame(), primary.visibleFrame());
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(visible.origin, NSSize::new(40.0, 40.0)),
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.orderFrontRegardless();
    let known = window
        .contentView()
        .and_then(|view| spot_of(NonNull::from(&*view).cast()));
    window.orderOut(None);
    window.close();
    let wanted = flipped(NSEvent::mouseLocation(), visible, frame.size.height);
    known.map(|known| (known, wanted))
}

fn holds(frame: NSRect, at: NSPoint) -> bool {
    at.x >= frame.origin.x
        && at.x <= frame.origin.x + frame.size.width
        && at.y >= frame.origin.y
        && at.y <= frame.origin.y + frame.size.height
}

pub fn flipped(at: NSPoint, visible: NSRect, primary_height: f64) -> Spot {
    Spot {
        x: at.x,
        y: primary_height - at.y,
        left: visible.origin.x,
        top: primary_height - (visible.origin.y + visible.size.height),
        right: visible.origin.x + visible.size.width,
        bottom: primary_height - visible.origin.y,
    }
}

#[cfg(test)]
#[path = "pointer_test.rs"]
mod tests;
