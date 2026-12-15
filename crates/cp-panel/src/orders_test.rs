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
