use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{ClassType, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSPanel, NSResponder, NSView, NSWindow, NSWindowAnimationBehavior,
    NSWindowOrderingMode, NSWindowStyleMask,
};
use objc2_foundation::{MainThreadMarker, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize};
use std::cell::Cell;
use std::ffi::c_void;
use std::ptr::NonNull;

define_class!(
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CopyPasteBubble"]
    struct Keyless;

    impl Keyless {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            false
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main(&self) -> bool {
            false
        }
    }
);

const BAR: NSWindowStyleMask = NSWindowStyleMask::Titled
    .union(NSWindowStyleMask::Closable)
    .union(NSWindowStyleMask::Miniaturizable);

thread_local! {
    static BORN_AS: Cell<Option<&'static AnyClass>> = const { Cell::new(None) };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Worn {
    pub keyless: bool,
    pub never_activates: bool,
    pub lets_clicks_through: bool,
    pub see_through: bool,
    pub without_shadow: bool,
    pub appears_at_once: bool,
    pub corner: Option<f64>,
    pub clipped: bool,
    pub rides_the_panel: bool,
    pub leaves_the_panel: bool,
    pub refuses_the_keys: bool,
    pub without_a_bar: bool,
    pub back_as_it_was: bool,
}

fn window_of(ns_view: NonNull<c_void>) -> Option<Retained<NSWindow>> {
    MainThreadMarker::new()?;
    let view: &NSView = unsafe { ns_view.cast::<NSView>().as_ref() };
    view.window()
}

pub fn born(ns_view: NonNull<c_void>, corner: f64) -> bool {
    let Some(window) = window_of(ns_view) else {
        return false;
    };
    dress(&window, corner)
}

fn dress(window: &NSWindow, corner: f64) -> bool {
    if !window.isKindOfClass(Keyless::class()) {
        let object: &AnyObject = window.as_ref();
        if !crate::floating::fits(Keyless::class(), object.class()) {
            return false;
        }
        // the title bar watches the window by its class: once that changes, taking the bar off aborts
        window.setStyleMask(window.styleMask().difference(BAR));
        BORN_AS.with(|born| born.set(Some(object.class())));
        unsafe { AnyObject::set_class(object, Keyless::class()) };
    }
    window.setStyleMask(window.styleMask() | NSWindowStyleMask::NonactivatingPanel);
    window.setHidesOnDeactivate(false);
    window.setIgnoresMouseEvents(true);
    window.setHasShadow(false);
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    rounded(window, corner);
    true
}

pub fn grounded(ns_view: NonNull<c_void>) -> bool {
    let Some(window) = window_of(ns_view) else {
        return false;
    };
    unworn(&window)
}

fn unworn(window: &NSWindow) -> bool {
    let Some(born) = BORN_AS.with(Cell::get) else {
        return false;
    };
    if !window.isKindOfClass(Keyless::class()) {
        return false;
    }
    if let Some(parent) = window.parentWindow() {
        parent.removeChildWindow(window);
    }
    let object: &AnyObject = window.as_ref();
    unsafe { AnyObject::set_class(object, born) };
    true
}

pub fn corner(ns_view: NonNull<c_void>, corner: f64) -> bool {
    let Some(window) = window_of(ns_view) else {
        return false;
    };
    rounded(&window, corner)
}

fn rounded(window: &NSWindow, corner: f64) -> bool {
    let Some(view) = window.contentView() else {
        return false;
    };
    view.setWantsLayer(true);
    let mut layer: Option<Retained<AnyObject>> = unsafe { msg_send![&*view, layer] };
    if layer.is_none() {
        let made: Option<Retained<AnyObject>> = unsafe { msg_send![&*view, makeBackingLayer] };
        if let Some(made) = made.as_deref() {
            let () = unsafe { msg_send![&*view, setLayer: made] };
        }
        layer = unsafe { msg_send![&*view, layer] };
    }
    let Some(layer) = layer else {
        return false;
    };
    let () = unsafe { msg_send![&*layer, setCornerRadius: corner] };
    let () = unsafe { msg_send![&*layer, setMasksToBounds: true] };
    true
}

fn corner_of(window: &NSWindow) -> (Option<f64>, bool) {
    let Some(view) = window.contentView() else {
        return (None, false);
    };
    let layer: Option<Retained<AnyObject>> = unsafe { msg_send![&*view, layer] };
    let Some(layer) = layer else {
        return (None, false);
    };
    let radius: f64 = unsafe { msg_send![&*layer, cornerRadius] };
    let clipped: bool = unsafe { msg_send![&*layer, masksToBounds] };
    (Some(radius), clipped)
}

pub fn ordered(ns_view: NonNull<c_void>, panel: Option<NonNull<c_void>>, shown: bool) -> bool {
    let Some(window) = window_of(ns_view) else {
        return false;
    };
    let parent = panel.and_then(window_of);
    order(&window, parent.as_deref(), shown);
    true
}

pub fn on_screen(ns_view: NonNull<c_void>) -> Option<bool> {
    window_of(ns_view).map(|window| window.isVisible())
}

fn order(window: &NSWindow, parent: Option<&NSWindow>, shown: bool) {
    let was = window.parentWindow();
    if !shown {
        if let Some(was) = was {
            was.removeChildWindow(window);
        }
        window.orderOut(None);
        return;
    }
    if let Some(parent) = parent
        && was.as_deref().is_none_or(|was| !std::ptr::eq(was, parent))
    {
        if let Some(was) = was {
            was.removeChildWindow(window);
        }
        unsafe { parent.addChildWindow_ordered(window, NSWindowOrderingMode::Above) };
    }
    window.orderFrontRegardless();
}

fn plain(mtm: MainThreadMarker, style: NSWindowStyleMask) -> Retained<NSWindow> {
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(40.0, 40.0)),
            style,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window
}

pub fn a_bubble_would_wear(corner: f64) -> Option<Worn> {
    let mtm = MainThreadMarker::new()?;
    let panel = plain(mtm, NSWindowStyleMask::Borderless);
    let bubble = plain(mtm, BAR | NSWindowStyleMask::Resizable);
    panel.makeKeyAndOrderFront(None);
    let dressed = dress(&bubble, corner);
    let without_a_bar = !bubble.styleMask().intersects(BAR);
    let keyless = dressed && !bubble.canBecomeKeyWindow() && !bubble.canBecomeMainWindow();
    order(&bubble, Some(&panel), true);
    let rides_the_panel = bubble
        .parentWindow()
        .is_some_and(|parent| std::ptr::eq(&*parent, &*panel));
    bubble.makeKeyWindow();
    let refuses_the_keys = !bubble.isKeyWindow();
    let (radius, clipped) = corner_of(&bubble);
    let worn = Worn {
        keyless,
        never_activates: bubble
            .styleMask()
            .contains(NSWindowStyleMask::NonactivatingPanel),
        lets_clicks_through: bubble.ignoresMouseEvents(),
        see_through: !bubble.isOpaque(),
        without_shadow: !bubble.hasShadow(),
        appears_at_once: bubble.animationBehavior() == NSWindowAnimationBehavior::None,
        corner: radius,
        clipped,
        rides_the_panel,
        leaves_the_panel: false,
        refuses_the_keys,
        without_a_bar,
        back_as_it_was: false,
    };
    order(&bubble, None, false);
    let leaves_the_panel = bubble.parentWindow().is_none() && !bubble.isVisible();
    bubble.setStyleMask(NSWindowStyleMask::Borderless);
    let worn = Worn {
        leaves_the_panel,
        back_as_it_was: unworn(&bubble) && !bubble.isKindOfClass(Keyless::class()),
        ..worn
    };
    bubble.close();
    panel.orderOut(None);
    panel.close();
    Some(worn)
}

#[cfg(test)]
#[path = "bubble_test.rs"]
mod tests;
