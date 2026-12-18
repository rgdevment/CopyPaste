use windows::Services::Store::StoreContext;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Recovery::{
    RESTART_NO_CRASH, RESTART_NO_HANG, RESTART_NO_REBOOT, RegisterApplicationRestart,
};
use windows::Win32::UI::Shell::IInitializeWithWindow;
use windows::core::{HSTRING, Interface};

pub fn reopen_when_replaced() -> windows::core::Result<()> {
    let same_line = HSTRING::new();
    unsafe {
        RegisterApplicationRestart(
            &same_line,
            RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_REBOOT,
        )
    }
}

pub fn store_context(window: isize) -> windows::core::Result<StoreContext> {
    crate::com::join_the_apartment();
    let shop = StoreContext::GetDefault()?;
    let owner: IInitializeWithWindow = shop.cast()?;
    unsafe { owner.Initialize(HWND(window as *mut core::ffi::c_void)) }?;
    Ok(shop)
}

#[cfg(test)]
#[path = "store_test.rs"]
mod tests;
