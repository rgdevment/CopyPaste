use std::ffi::c_void;

type CFStringRef = *const c_void;
type CFRunLoopRef = *mut c_void;
type CFRunLoopTimerRef = *mut c_void;
type Fired = extern "C" fn(CFRunLoopTimerRef, *mut c_void);

#[repr(C)]
struct CFRunLoopTimerContext {
    version: isize,
    info: *mut c_void,
    retain: *const c_void,
    release: *const c_void,
    copy_description: *const c_void,
}

unsafe extern "C" {
    static kCFRunLoopDefaultMode: CFStringRef;
    static kCFRunLoopCommonModes: CFStringRef;
    fn CFRunLoopRunInMode(
        mode: CFStringRef,
        seconds: f64,
        return_after_source_handled: bool,
    ) -> i32;
    fn CFRunLoopGetMain() -> CFRunLoopRef;
    fn CFAbsoluteTimeGetCurrent() -> f64;
    fn CFRunLoopTimerCreate(
        allocator: *const c_void,
        fire_date: f64,
        interval: f64,
        flags: usize,
        order: isize,
        callout: Fired,
        context: *mut CFRunLoopTimerContext,
    ) -> CFRunLoopTimerRef;
    fn CFRunLoopAddTimer(run_loop: CFRunLoopRef, timer: CFRunLoopTimerRef, mode: CFStringRef);
}

pub fn pump(seconds: f64) {
    unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, seconds, false) };
}

extern "C" fn fired(_timer: CFRunLoopTimerRef, info: *mut c_void) {
    let each: &dyn Fn() = unsafe { &**info.cast::<Box<dyn Fn()>>() };
    each();
}

pub fn every(seconds: f64, each: Box<dyn Fn()>) -> bool {
    if seconds <= 0.0 {
        return false;
    }
    let info = Box::into_raw(Box::new(each)).cast::<c_void>();
    let mut context = CFRunLoopTimerContext {
        version: 0,
        info,
        retain: std::ptr::null(),
        release: std::ptr::null(),
        copy_description: std::ptr::null(),
    };
    let now = unsafe { CFAbsoluteTimeGetCurrent() };
    let timer = unsafe {
        CFRunLoopTimerCreate(
            std::ptr::null(),
            now + seconds,
            seconds,
            0,
            0,
            fired,
            &raw mut context,
        )
    };
    if timer.is_null() {
        return false;
    }
    let main = unsafe { CFRunLoopGetMain() };
    let modes = unsafe { kCFRunLoopCommonModes };
    unsafe { CFRunLoopAddTimer(main, timer, modes) };
    true
}

#[cfg(test)]
#[path = "runloop_test.rs"]
mod tests;
