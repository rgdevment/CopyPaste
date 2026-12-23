use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, GetSysColor};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

pub fn wants_contrast() -> Option<bool> {
    let size = u32::try_from(std::mem::size_of::<HIGHCONTRASTW>()).ok()?;
    let mut said = HIGHCONTRASTW {
        cbSize: size,
        ..Default::default()
    };
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            size,
            Some((&raw mut said).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
        )
    }
    .ok()?;
    Some(said.dwFlags.contains(HCF_HIGHCONTRASTON))
}

pub fn window_is_light() -> bool {
    reads_light(unsafe { GetSysColor(COLOR_WINDOW) })
}

fn reads_light(colour: u32) -> bool {
    let [red, green, blue, _] = colour.to_le_bytes().map(u32::from);
    299 * red + 587 * green + 114 * blue >= 128_000
}

#[cfg(test)]
#[path = "contrast_test.rs"]
mod tests;
