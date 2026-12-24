use super::*;

fn once_on_a_testing_platform() {
    thread_local! {
        static READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if !READY.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
}

fn panel_with(count: i32) -> Panel {
    once_on_a_testing_platform();
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    let cards = (1..=count)
        .map(|id| crate::Card {
            id,
            kind: "text".into(),
            shut_px: 40.0,
            ..Default::default()
        })
        .collect::<Vec<_>>();
    panel.set_cards(std::rc::Rc::new(slint::VecModel::from(cards)).into());
    panel.set_current(0);
    panel.show().expect("the panel shows");
    panel
}

#[test]
fn a_scroll_nudge_scrolls_the_list_under_the_middle_of_the_panel() {
    let panel = panel_with(40);
    assert_eq!(panel.get_scroll_y(), 0.0);
    nudged(&panel, false);
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(2_000));
    assert!(panel.get_scroll_y() < 0.0, "{}", panel.get_scroll_y());
}

#[test]
fn a_down_nudge_moves_the_mark_to_the_next_card() {
    let panel = panel_with(5);
    panel.invoke_focus_search();
    nudged(&panel, true);
    assert_eq!(panel.get_current(), 1);
}

#[test]
fn a_paste_queued_while_the_history_was_waited_for_is_left_out() {
    for order in ["plain", "forms"] {
        assert!(stale(order, true, Duration::ZERO), "{order}");
        assert!(!stale(order, false, Duration::ZERO), "{order} on time");
        assert!(!stale(order, true, WAS_QUEUED_WITHIN), "{order} afterwards");
    }
}

#[test]
fn what_is_not_a_paste_is_obeyed_however_late_the_history_opened() {
    for order in ["show", "hide", "quit", "sweep", "tagged"] {
        assert!(!stale(order, true, Duration::ZERO), "{order}");
    }
}

#[test]
fn the_key_of_an_order_keeps_its_number() {
    assert_eq!(key_of("empty hour #4").as_deref(), Some("hour #4"));
    assert_eq!(key_of("empty").as_deref(), Some("empty"));
    assert_eq!(key_of("empty kind ip #9").as_deref(), Some("kind ip #9"));
}

#[test]
fn a_number_does_not_make_an_order_of_what_is_none() {
    assert_eq!(key_of("empty year #4"), None);
    assert_eq!(key_of("show #4"), None);
}
