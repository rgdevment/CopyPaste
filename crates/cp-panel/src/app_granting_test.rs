use super::*;
use crate::app::marked_tests::press;
use crate::app::tests::{Bench, bench_of, tick};
use crate::granting::{LOOKS, asked_and_opened, granted, revoked, without_permission};
use cp_core::paste::Failure;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, WindowEvent};

fn denied() -> Bench {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    without_permission();
    refuse(&bench, Failure::SendDenied);
    bench
}

fn refuse(bench: &Bench, why: Failure) {
    unpasted(&bench.panel, &bench.app.state, 0, why, Going::AtOnce);
    bench.panel.invoke_focus_search();
    tick(300);
}

fn strike(bench: &Bench, text: impl Into<slint::SharedString>) {
    press(&bench.panel, &[], &text.into());
    tick(300);
}

fn offers(bench: &Bench) -> bool {
    !bench.panel.get_grant().line.is_empty()
}

fn look() {
    tick(u64::try_from(LOOKS.as_millis()).unwrap_or(u64::MAX) + 100);
}

fn button(bench: &Bench, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&bench.panel, label)
        .next()
        .unwrap_or_else(|| panic!("no button says {label}"))
}

#[test]
fn a_paste_without_the_permission_offers_to_grant_it_and_stays_until_it_is_used() {
    let bench = denied();
    assert!(offers(&bench));
    assert!(!bench.panel.get_complaining());
    tick(60_000);
    assert!(offers(&bench));
    assert_eq!(asked_and_opened(), (0, 0));
}

#[test]
fn every_other_failure_keeps_its_passing_excuse() {
    let bench = bench_of(2, false, |at| format!("clip {at}"));
    without_permission();
    refuse(&bench, Failure::TargetGone);
    assert!(!offers(&bench));
    assert!(bench.panel.get_complaining());
}

#[test]
fn return_asks_first_and_opens_the_settings_after() {
    let bench = denied();
    let first = bench.panel.get_grant().take;
    strike(&bench, Key::Return);
    assert_eq!(asked_and_opened(), (1, 0));
    assert!(!bench.panel.window().is_visible());
    refuse(&bench, Failure::SendDenied);
    assert_ne!(bench.panel.get_grant().take, first);
    strike(&bench, Key::Return);
    assert_eq!(asked_and_opened(), (1, 1));
    assert!(!offers(&bench));
    assert!(!bench.panel.window().is_visible());
}

#[test]
fn a_held_return_does_not_ask() {
    let bench = denied();
    bench
        .panel
        .window()
        .dispatch_event(WindowEvent::KeyPressRepeated {
            text: Key::Return.into(),
        });
    tick(300);
    assert_eq!(asked_and_opened(), (0, 0));
    assert!(offers(&bench));
}

#[test]
fn a_click_asks_too() {
    let bench = denied();
    let take = bench.panel.get_grant().take;
    button(&bench, &take).invoke_accessible_default_action();
    assert_eq!(asked_and_opened(), (1, 0));
}

#[test]
fn escape_puts_the_offer_away_and_leaves_the_panel() {
    let bench = denied();
    strike(&bench, Key::Escape);
    assert!(!offers(&bench));
    assert!(bench.panel.window().is_visible());
    assert_eq!(bench.panel.get_notice_at(), -1);
}

#[test]
fn not_now_puts_the_offer_away() {
    let bench = denied();
    strike(&bench, Key::LeftArrow);
    strike(&bench, Key::Return);
    assert!(!offers(&bench));
    assert_eq!(asked_and_opened(), (0, 0));
}

#[test]
fn the_arrows_leave_the_offer_and_come_back_to_it() {
    let bench = denied();
    strike(&bench, Key::DownArrow);
    assert_eq!(bench.panel.get_notice_at(), -1);
    assert!(offers(&bench));
    strike(&bench, Key::UpArrow);
    assert_eq!(bench.panel.get_notice_at(), 0);
}

#[test]
fn searching_puts_the_offer_away() {
    let bench = denied();
    strike(&bench, "c");
    assert_eq!(bench.panel.get_query(), "c");
    assert!(!offers(&bench));
}

#[test]
fn it_goes_by_itself_once_the_permission_is_granted_and_asks_afresh_next_time() {
    let bench = denied();
    let first = bench.panel.get_grant().take;
    granted();
    look();
    assert!(!offers(&bench));
    revoked();
    refuse(&bench, Failure::SendDenied);
    assert_eq!(bench.panel.get_grant().take, first);
}

#[test]
fn the_panel_opens_without_an_old_offer() {
    let bench = denied();
    let _ = bench.panel.hide();
    look();
    assert!(!offers(&bench));
    refuse(&bench, Failure::SendDenied);
    let _ = bench.panel.hide();
    appear(&bench.panel);
    assert!(!offers(&bench));
}

#[test]
fn it_is_marked_even_when_the_paste_came_from_the_sheet() {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    without_permission();
    bench.panel.set_sheet_open(true);
    tick(300);
    bench.panel.set_sheet_open(false);
    refuse(&bench, Failure::SendDenied);
    assert_eq!(bench.panel.get_notice_at(), 1);
}

#[test]
fn it_takes_the_place_of_the_new_version_until_it_goes() {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    without_permission();
    bench.panel.set_update_line("CoPanda 4".into());
    refuse(&bench, Failure::SendDenied);
    let shown = |bench: &Bench, strip: &str| {
        ElementHandle::find_by_element_type_name(&bench.panel, strip).count()
    };
    assert_eq!(
        (shown(&bench, "GrantStrip"), shown(&bench, "NewerStrip")),
        (1, 0)
    );
    strike(&bench, Key::Escape);
    assert_eq!(
        (shown(&bench, "GrantStrip"), shown(&bench, "NewerStrip")),
        (0, 1)
    );
}

#[test]
fn a_reader_hears_the_notice_the_button_and_its_key() {
    let bench = denied();
    tick(2_000);
    let grant = bench.panel.get_grant();
    assert_eq!(
        bench.panel.get_told(),
        format!("{}, {}, {}", grant.line, grant.take, grant.key)
    );
    strike(&bench, Key::LeftArrow);
    assert_eq!(
        bench.panel.get_told(),
        format!("{}, {}, {}", grant.line, grant.later, grant.key)
    );
}

#[test]
fn a_clicked_paste_keeps_the_cards_still_until_a_double_click_is_over() {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    without_permission();
    unpasted(
        &bench.panel,
        &bench.app.state,
        0,
        Failure::SendDenied,
        Going::Lingering,
    );
    assert!(!offers(&bench));
    tick(10);
    assert!(!offers(&bench));
    tick(600);
    assert!(offers(&bench));
}

#[test]
fn a_clicked_paste_offers_nothing_once_the_panel_has_gone() {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    without_permission();
    unpasted(
        &bench.panel,
        &bench.app.state,
        0,
        Failure::SendDenied,
        Going::Lingering,
    );
    let _ = bench.panel.hide();
    tick(600);
    assert!(!offers(&bench));
}

fn opened_again(bench: &Bench) {
    let _ = bench.panel.hide();
    look();
    let _ = bench.panel.show();
    appear(&bench.panel);
    tick(300);
}

#[test]
fn what_was_asked_and_is_still_missing_is_offered_again_without_taking_return() {
    let bench = denied();
    let first = bench.panel.get_grant().line;
    strike(&bench, Key::Return);
    opened_again(&bench);
    assert!(offers(&bench));
    assert_eq!(bench.panel.get_notice_at(), -1);
    let line = bench.panel.get_grant().line;
    assert!(line.len() < first.len() && first.starts_with(line.as_str()));
    strike(&bench, Key::Escape);
    assert_eq!(asked_and_opened(), (1, 0));
}

#[test]
fn once_put_away_it_does_not_come_back_by_itself() {
    let bench = denied();
    strike(&bench, Key::Return);
    opened_again(&bench);
    strike(&bench, Key::UpArrow);
    strike(&bench, Key::Escape);
    assert!(!offers(&bench));
    opened_again(&bench);
    assert!(!offers(&bench));
}

#[test]
fn once_granted_with_the_panel_away_it_does_not_come_back() {
    let bench = denied();
    let first = bench.panel.get_grant().take;
    strike(&bench, Key::Return);
    let _ = bench.panel.hide();
    granted();
    opened_again(&bench);
    assert!(!offers(&bench));
    revoked();
    refuse(&bench, Failure::SendDenied);
    assert_eq!(bench.panel.get_grant().take, first);
}

#[test]
fn searching_within_the_wait_after_a_click_leaves_the_offer_out() {
    let bench = bench_of(6, false, |at| format!("clip {at}"));
    without_permission();
    unpasted(
        &bench.panel,
        &bench.app.state,
        0,
        Failure::SendDenied,
        Going::Lingering,
    );
    bench.panel.invoke_focus_search();
    press(&bench.panel, &[], &"c".into());
    tick(600);
    assert_eq!(bench.panel.get_query(), "c");
    assert!(!offers(&bench));
}
