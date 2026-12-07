use std::cell::RefCell;
use tauri::image::Image;
use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub const ID: &str = "copypaste";

pub const PRIVATE: &str = "private";

const PRIVATE_AT: usize = 2;

#[cfg(not(debug_assertions))]
pub const GUID: u128 = 0xa049_0bd6_732c_4bf4_a770_796c_6dbc_850a;
#[cfg(debug_assertions)]
pub const GUID: u128 = 0x904b_90f8_d88b_4ff1_9df1_9704_d7c2_fe43;

struct Held {
    icon: TrayIcon,
    menu: Menu,
    items: Vec<MenuItem>,
    private: CheckMenuItem,
    gap: PredefinedMenuItem,
    shown: bool,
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

pub fn raise(entries: [(&str, &str); 4], private: &str, picture: &Image<'_>) -> Option<()> {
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
    let private = CheckMenuItem::with_id(PRIVATE, private, true, true, None);
    let gap = PredefinedMenuItem::separator();
    HELD.with(|held| {
        *held.borrow_mut() = Some(Held {
            icon,
            menu,
            items,
            private,
            gap,
            shown: false,
            guid,
        });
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

pub fn reword(words: [&str; 4], private: &str) {
    HELD.with(|held| {
        if let Some(held) = held.borrow().as_ref() {
            for (item, said) in held.items.iter().zip(words) {
                item.set_text(said);
            }
            held.private.set_text(private);
        }
    });
}

pub fn show_private(on: bool) {
    HELD.with(|held| {
        let mut held = held.borrow_mut();
        let Some(held) = held.as_mut() else {
            return;
        };
        let placed = match (held.shown, on) {
            (true, true) => {
                held.private.set_checked(true);
                Ok(())
            }
            (false, false) => Ok(()),
            (false, true) => held
                .menu
                .insert_items(&[&held.gap, &held.private], PRIVATE_AT)
                .map(|()| held.private.set_checked(true)),
            (true, false) => held
                .menu
                .remove(&held.private)
                .and_then(|()| held.menu.remove(&held.gap)),
        };
        match placed {
            Ok(()) => held.shown = on,
            Err(why) => crate::note::note(&format!(
                "the tray could not say whether private windows are kept: {why}"
            )),
        }
    });
}

pub fn forget() {
    HELD.with(|held| held.borrow_mut().take());
}
