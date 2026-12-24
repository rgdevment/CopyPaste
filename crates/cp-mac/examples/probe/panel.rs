fn the_panel_and_its_windows(b: &mut Battery) {
    b.group("S · The panel and the settings window");

    let floated = cp_mac_sys::floating::a_panel_would_float();

    b.case(
        "S1",
        "the panel becomes a panel that takes the keys without waking the app",
        || {
            let floated = floated.ok_or("this needs the main thread and a window of its own")?;
            if !floated.became_a_panel {
                return Err("the window never became a panel".into());
            }
            if !floated.never_activates {
                return Err("the panel would bring the whole app forward".into());
            }
            Ok(())
        },
    );

    b.case(
        "S2",
        "the panel shows up over an app in full screen and on the space in use",
        || {
            let floated = floated.ok_or("this needs the main thread and a window of its own")?;
            if !floated.joins_full_screen {
                return Err("over a full screen app the panel would open on another space".into());
            }
            if !floated.follows_the_space {
                return Err("the panel would drag the user back to where it was last shown".into());
            }
            Ok(())
        },
    );

    b.case(
        "S3",
        "the panel goes back to the window it was, so closing it with an observer on it does not abort",
        || {
            let floated = floated.ok_or("this needs the main thread and a window of its own")?;
            if !floated.back_as_it_was {
                return Err("the window kept the panel class, and AppKit aborts when it is let go".into());
            }
            Ok(())
        },
    );

    b.case_or_skip("S4", "the panel takes the keys when it is put in front", || {
        let floated = floated.ok_or("this needs the main thread and a window of its own")?;
        if floated.took_the_keys {
            if !floated.counts_as_ours {
                return Err("the panel holds the keys yet the app does not count it as its own".into());
            }
            return Ok(());
        }
        Err(format!(
            "{SKIPPED}no window can take the keys without a session on screen"
        ))
    });

    b.case(
        "S9",
        "a panel lingering after a click paste lets go of the keys and takes them again after",
        || {
            let floated = floated.ok_or("this needs the main thread and a window of its own")?;
            if !floated.lingers_without_the_keys {
                return Err(
                    "a lingering panel could still take the keys, so the paste would land in it"
                        .into(),
                );
            }
            if !floated.keys_come_back {
                return Err("the panel stays without the keys once it is done lingering".into());
            }
            Ok(())
        },
    );

    let worn = cp_mac_sys::bubble::a_bubble_would_wear(12.0);

    b.case(
        "S10",
        "the full-text bubble rides the panel as its child and never takes the keys",
        || {
            let worn = worn.ok_or("this needs the main thread and windows of its own")?;
            if !worn.keyless || !worn.refuses_the_keys {
                return Err("the bubble could take the keys, and the panel would hide".into());
            }
            if !worn.never_activates {
                return Err("the bubble would bring the whole app forward".into());
            }
            if !worn.lets_clicks_through {
                return Err("the bubble would catch the pointer meant for the list".into());
            }
            if !worn.rides_the_panel {
                return Err("the bubble is not a child of the panel".into());
            }
            if !worn.leaves_the_panel {
                return Err("the hidden bubble is still tied to the panel or on screen".into());
            }
            if !worn.without_a_bar {
                return Err("the bubble kept its title bar, and AppKit aborts when it goes".into());
            }
            if !worn.back_as_it_was {
                return Err("the bubble kept its class, and AppKit aborts when it is let go".into());
            }
            Ok(())
        },
    );

    b.case(
        "S11",
        "the full-text bubble draws no box around itself: see-through, unshadowed, clipped to its corners",
        || {
            let worn = worn.ok_or("this needs the main thread and windows of its own")?;
            if !worn.see_through {
                return Err("the bubble's window is opaque".into());
            }
            if !worn.without_shadow {
                return Err("the bubble casts the shadow of a square window".into());
            }
            if !worn.appears_at_once {
                return Err("AppKit would animate the bubble in and out".into());
            }
            if worn.corner != Some(12.0) || !worn.clipped {
                return Err(format!(
                    "the bubble's corners are not clipped: {:?}, {}",
                    worn.corner, worn.clipped
                ));
            }
            Ok(())
        },
    );

    b.case(
        "S5",
        "the settings window keeps close and minimise and loses zoom",
        || {
            let buttons = cp_mac_sys::titlebar::a_titled_window_would_lose_zoom()
                .ok_or("this needs the main thread and a window with buttons")?;
            if buttons.zoom_shown {
                return Err("the green button is still there".into());
            }
            if !buttons.close_shown || !buttons.minimise_shown {
                return Err(format!("the other buttons went with it: {buttons:?}"));
            }
            Ok(())
        },
    );

    b.case(
        "S6",
        "the pointer sits on a screen whose visible part holds it",
        || {
            let spot = cp_mac_sys::pointer::spot().ok_or("this needs the main thread and a screen")?;
            if spot.right <= spot.left || spot.bottom <= spot.top {
                return Err(format!("the visible part of the screen is empty: {spot:?}"));
            }
            Ok(())
        },
    );

    b.case(
        "S12",
        "a window knows the visible part of the screen it stands on, so the bubble stays inside",
        || {
            let (known, wanted) = cp_mac_sys::pointer::a_window_would_know_its_screen()
                .ok_or("this needs the main thread, a screen and a window of its own")?;
            let area = |spot: cp_mac_sys::pointer::Spot| {
                (spot.left, spot.top, spot.right, spot.bottom)
            };
            if area(known) != area(wanted) {
                return Err(format!("it knows {known:?} and stands on {wanted:?}"));
            }
            Ok(())
        },
    );

    b.case(
        "S7",
        "the panel stays put when the app loses focus and shows without an animation of its own",
        || {
            let floated = floated.ok_or("this needs the main thread and a window of its own")?;
            if !floated.stays_when_left {
                return Err("AppKit would hide the panel behind the app's back".into());
            }
            if !floated.appears_at_once {
                return Err("AppKit would animate the panel in and out".into());
            }
            Ok(())
        },
    );

    b.case(
        "S8",
        "the theme is read from the appearance the app wears, on the main thread",
        || {
            cp_mac_sys::theme::wants_light()
                .map(|_| ())
                .ok_or_else(|| "the theme could not be read at all".into())
        },
    );
}
