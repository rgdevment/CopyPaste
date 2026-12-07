use std::cell::RefCell;
use tauri::image::Image;
use tray_icon::menu::{Menu, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub const ID: &str = "copypaste";

#[cfg(not(debug_assertions))]
pub const GUID: u128 = 0xa049_0bd6_732c_4bf4_a770_796c_6dbc_850a;
#[cfg(debug_assertions)]
pub const GUID: u128 = 0x904b_90f8_d88b_4ff1_9df1_9704_d7c2_fe43;

struct Held {
    icon: TrayIcon,
    items: Vec<MenuItem>,
    guid: Option<u128>,
}

thread_local! {
    static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
}

fn built(menu: &Menu, picture: &Image<'_>, guid: Option<u128>) -> Option<TrayIcon> {
    let icon = Icon::from_rgba(picture.rgba().to_vec(), picture.width(), picture.height()).ok()?;
    let builder = TrayIconBuilder::new()
        .with_id(ID)
        .with_icon(icon)
        .with_tooltip("CoPanda")
        .with_menu(Box::new(menu.clone()))
        .with_menu_on_left_click(false);
    let builder = match guid {
        Some(guid) => builder.with_guid(guid),
        None => builder,
    };
    builder.build().ok()
}

pub fn raise(entries: [(&str, &str); 4], picture: &Image<'_>) -> Option<()> {
    let items: Vec<MenuItem> = entries
        .iter()
        .map(|(id, said)| MenuItem::with_id(*id, *said, true, None))
        .collect();
    let menu = Menu::new();
    for item in &items {
        menu.append(item).ok()?;
    }
    let mut guid = Some(GUID);
    let mut icon = built(&menu, picture, guid)?;
    if !cp_win_sys::notify::retip(icon.window_handle() as isize, GUID, "CoPanda") {
        if cp_win_sys::notify::taskbar_up() {
            crate::note::note(
                "Windows refused the tray icon's GUID, so it goes in without one and keeps no taskbar place",
            );
            drop(icon);
            guid = None;
            icon = built(&menu, picture, guid)?;
        } else {
            crate::note::note("the tray icon waits for the taskbar to come up");
        }
    }
    HELD.with(|held| {
        *held.borrow_mut() = Some(Held { icon, items, guid });
    });
    Some(())
}

pub fn retip(said: &str) {
    HELD.with(|held| {
        let held = held.borrow();
        match held.as_ref() {
            Some(Held {
                icon,
                guid: Some(guid),
                ..
            }) => {
                cp_win_sys::notify::retip(icon.window_handle() as isize, *guid, said);
            }
            Some(Held { icon, .. }) => {
                let _ = icon.set_tooltip(Some(said));
            }
            None => {}
        }
    });
}

pub fn reword(words: [&str; 4]) {
    HELD.with(|held| {
        if let Some(held) = held.borrow().as_ref() {
            for (item, said) in held.items.iter().zip(words) {
                item.set_text(said);
            }
        }
    });
}

pub fn forget() {
    HELD.with(|held| held.borrow_mut().take());
}
