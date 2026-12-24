use super::*;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const HEAD: f32 = 23.0;
const GAP: f32 = 6.0;
const SHUT: f32 = 58.0;
const OPEN: f32 = 190.0;
const BIG: f32 = 340.0;

thread_local! {
    static PLATFORM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn card(id: i32) -> Card {
    Card {
        id,
        kind: "text".into(),
        title: format!("card {id}").into(),
        body: "some words".into(),
        face: "words".into(),
        opened: "some words\nmore words\nand more".into(),
        shut_lines: 1,
        open_lines: 3,
        shut_px: SHUT,
        open_px: if id == 1 { BIG } else { OPEN },
        heads_group: id == 0,
        group_said: "Hoy".into(),
        can_drag: true,
        ..Default::default()
    }
}

pub struct Bench {
    pub panel: Panel,
    cards: Rc<VecModel<Card>>,
    pasted: Rc<RefCell<Vec<i32>>>,
    moved: Rc<RefCell<Vec<i32>>>,
    tapped: Rc<RefCell<Vec<(i32, bool)>>>,
}

pub fn tick(ms: u64) {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(ms));
}

fn height_of(cards: &VecModel<Card>, open: Option<usize>, index: usize) -> f32 {
    let card = cards.row_data(index).expect("a row");
    let head = if card.heads_group { HEAD } else { 0.0 };
    head + if open == Some(index) {
        card.open_px
    } else {
        card.shut_px
    }
}

fn span_of(cards: &VecModel<Card>, open: Option<usize>, index: usize) -> (f32, f32) {
    let top = (0..index).map(|i| height_of(cards, open, i)).sum();
    (top, height_of(cards, open, index))
}

fn open_one(panel: &Panel) -> Option<usize> {
    (panel.get_opened() && panel.get_current() >= 0).then(|| panel.get_current() as usize)
}

pub fn bench(count: i32) -> Bench {
    if !PLATFORM.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    panel.on_ends_at(crate::app::moving::ends_at);
    let cards = Rc::new(VecModel::from((0..count).map(card).collect::<Vec<_>>()));
    panel.set_cards(cards.clone().into());
    panel.show().expect("the panel shows");
    let pasted = Rc::new(RefCell::new(Vec::new()));
    let seen = pasted.clone();
    panel.on_paste(move |id| seen.borrow_mut().push(id));
    let moved = Rc::new(RefCell::new(Vec::new()));
    let noted = moved.clone();
    let weak = panel.as_weak();
    let rows = cards.clone();
    panel.on_moved(move |index| {
        noted.borrow_mut().push(index);
        let panel = weak.unwrap();
        let (top, span) = span_of(&rows, open_one(&panel), index as usize);
        panel.set_scroll_y(crate::model::reveal(
            top,
            span,
            panel.get_scroll_y(),
            panel.get_viewport_height(),
        ));
    });
    let tapped = Rc::new(RefCell::new(Vec::new()));
    let counted = tapped.clone();
    panel.on_paste_clicked(move |id, plain| counted.borrow_mut().push((id, plain)));
    tick(600);
    Bench {
        panel,
        cards,
        pasted,
        moved,
        tapped,
    }
}

fn centre_of(bench: &Bench, index: usize) -> LogicalPosition {
    let panel = &bench.panel;
    let (top, span) = span_of(&bench.cards, open_one(panel), index);
    let head = if bench.cards.row_data(index).expect("a row").heads_group {
        HEAD
    } else {
        0.0
    };
    let list_top = panel.get_list_top();
    let y = list_top + panel.get_scroll_y() + top + head + (span - head - GAP) / 2.0;
    LogicalPosition::new(200.0, y)
}

fn click(panel: &Panel, at: LogicalPosition, hold: u64) {
    let window = panel.window();
    window.dispatch_event(WindowEvent::PointerMoved { position: at });
    window.dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: PointerEventButton::Left,
    });
    tick(hold);
    window.dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: PointerEventButton::Left,
    });
}

#[test]
fn a_double_click_pastes_the_card_under_it_whatever_was_open_and_however_slow() {
    the_card_opened_at_the_bottom_ends_up_whole_on_screen();
    let mut failed = Vec::new();
    for gap in [150u64, 250, 350, 400] {
        for (open_first, target) in [
            (None, 1usize),
            (None, 4),
            (None, 7),
            (Some(0usize), 3),
            (Some(6), 2),
            (Some(2), 2),
            (Some(1), 2),
            (Some(1), 1),
        ] {
            let bench = bench(12);
            if let Some(first) = open_first {
                click(&bench.panel, centre_of(&bench, first), 60);
                tick(600);
            }
            bench.moved.borrow_mut().clear();
            let at = centre_of(&bench, target);
            let floor = bench.panel.get_list_top() + bench.panel.get_viewport_height();
            assert!(at.y < floor, "card {target} is out of sight at {}", at.y);
            click(&bench.panel, at, 90);
            tick(gap);
            click(&bench.panel, at, 90);
            tick(600);
            let pasted = bench.pasted.borrow().clone();
            let moved = bench.moved.borrow().clone();
            if pasted != [target as i32] || moved.iter().any(|&one| one != target as i32) {
                failed.push(format!(
                    "{gap} ms, open {open_first:?}, card {target}: pasted {pasted:?}, clicked {moved:?}"
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

fn the_card_opened_at_the_bottom_ends_up_whole_on_screen() {
    let bench = bench(12);
    let target = 7;
    click(&bench.panel, centre_of(&bench, target), 60);
    tick(600);
    let (top, span) = span_of(&bench.cards, open_one(&bench.panel), target);
    let bottom = top + span + bench.panel.get_scroll_y();
    assert!(
        bottom <= bench.panel.get_viewport_height(),
        "the open card ends at {bottom}, past {}",
        bench.panel.get_viewport_height()
    );
}

fn press(panel: &Panel, key: slint::platform::Key) {
    let window = panel.window();
    window.dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    window.dispatch_event(WindowEvent::KeyReleased { text: key.into() });
}

#[test]
fn enter_pastes_the_card_under_the_pointer_not_the_one_chosen_by_keys() {
    let bench = bench(6);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(0);
    bench.panel.set_hovered(3);
    press(&bench.panel, slint::platform::Key::Return);
    assert_eq!(*bench.pasted.borrow(), [3]);
    assert_eq!(bench.panel.get_current(), 3);
}

#[test]
fn enter_with_the_pointer_away_pastes_the_card_chosen_by_keys() {
    let bench = bench(6);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(2);
    bench.panel.set_hovered(-1);
    press(&bench.panel, slint::platform::Key::Return);
    assert_eq!(*bench.pasted.borrow(), [2]);
}

fn one_click_bench(count: i32) -> Bench {
    let bench = bench(count);
    bench.panel.set_one_click(true);
    tick(100);
    bench
}

fn shifted_click(panel: &Panel, at: LogicalPosition) {
    let window = panel.window();
    let shift: slint::SharedString = slint::platform::Key::Shift.into();
    window.dispatch_event(WindowEvent::KeyPressed {
        text: shift.clone(),
    });
    click(panel, at, 60);
    window.dispatch_event(WindowEvent::KeyReleased { text: shift });
}

fn grid_bench(count: i32) -> (Bench, f32) {
    let bench = one_click_bench(count);
    let top = bench.panel.get_list_top();
    bench.panel.set_layout("image".into());
    bench.panel.set_way("grid".into());
    let lines = (0..(count + 1) / 2).collect::<Vec<i32>>();
    bench.panel.set_grid_lines(VecModel::from_slice(&lines));
    tick(100);
    (bench, top)
}

fn grid_cell(bench: &Bench, top: f32, line: usize, left: bool) -> LogicalPosition {
    let cell = bench.panel.global::<crate::Theme>().get_cell();
    let y = top + line as f32 * cell + cell / 2.0 - 4.0;
    LogicalPosition::new(if left { 120.0 } else { 360.0 }, y)
}

#[test]
fn with_one_click_on_a_single_click_pastes_the_card_and_opens_nothing() {
    let bench = one_click_bench(8);
    click(&bench.panel, centre_of(&bench, 3), 60);
    tick(600);
    assert_eq!(*bench.tapped.borrow(), [(3, false)]);
    assert!(bench.pasted.borrow().is_empty());
    assert!(bench.moved.borrow().is_empty());
    assert_eq!(open_one(&bench.panel), None);
}

#[test]
fn with_one_click_on_shift_and_click_asks_for_plain() {
    let bench = one_click_bench(8);
    shifted_click(&bench.panel, centre_of(&bench, 2));
    tick(600);
    assert_eq!(*bench.tapped.borrow(), [(2, true)]);
    assert!(bench.pasted.borrow().is_empty());
}

#[test]
fn with_one_click_on_a_click_after_a_shift_click_is_not_plain() {
    let bench = one_click_bench(8);
    shifted_click(&bench.panel, centre_of(&bench, 2));
    tick(600);
    click(&bench.panel, centre_of(&bench, 4), 60);
    assert_eq!(*bench.tapped.borrow(), [(2, true), (4, false)]);
}

#[test]
fn with_one_click_on_dragging_a_card_past_the_start_does_not_paste_it() {
    let bench = one_click_bench(8);
    let window = bench.panel.window();
    let from = centre_of(&bench, 3);
    let to = LogicalPosition::new(from.x + 30.0, from.y);
    window.dispatch_event(WindowEvent::PointerMoved { position: from });
    window.dispatch_event(WindowEvent::PointerPressed {
        position: from,
        button: PointerEventButton::Left,
    });
    tick(60);
    window.dispatch_event(WindowEvent::PointerMoved { position: to });
    tick(60);
    window.dispatch_event(WindowEvent::PointerReleased {
        position: to,
        button: PointerEventButton::Left,
    });
    tick(600);
    assert!(bench.tapped.borrow().is_empty());
    assert!(bench.pasted.borrow().is_empty());
}

#[test]
fn with_one_click_on_a_click_while_the_sheet_is_open_only_closes_it() {
    let bench = one_click_bench(8);
    bench.panel.set_sheet_open(true);
    click(&bench.panel, centre_of(&bench, 3), 60);
    tick(600);
    assert!(!bench.panel.get_sheet_open());
    assert!(bench.tapped.borrow().is_empty());
    assert!(bench.pasted.borrow().is_empty());
}

#[test]
fn while_the_panel_lingers_a_click_fires_nothing() {
    let bench = one_click_bench(8);
    bench.panel.set_lingering(true);
    tick(100);
    click(&bench.panel, centre_of(&bench, 3), 60);
    tick(600);
    assert!(bench.tapped.borrow().is_empty());
    assert!(bench.pasted.borrow().is_empty());
    assert!(bench.moved.borrow().is_empty());
}

#[test]
fn with_one_click_on_a_click_on_the_image_grid_pastes_the_cell() {
    let (bench, top) = grid_bench(6);
    click(&bench.panel, grid_cell(&bench, top, 1, true), 60);
    tick(600);
    assert_eq!(*bench.tapped.borrow(), [(2, false)]);
    click(&bench.panel, grid_cell(&bench, top, 2, false), 60);
    tick(600);
    assert_eq!(*bench.tapped.borrow(), [(2, false), (5, false)]);
    assert!(bench.pasted.borrow().is_empty());
}

#[test]
fn with_one_click_on_a_double_click_on_the_image_grid_clicks_twice_and_never_pastes_the_old_way() {
    let (bench, top) = grid_bench(6);
    let at = grid_cell(&bench, top, 1, false);
    click(&bench.panel, at, 60);
    tick(100);
    click(&bench.panel, at, 60);
    tick(600);
    assert_eq!(bench.tapped.borrow().len(), 2);
    assert!(bench.pasted.borrow().is_empty());
}

#[test]
fn with_one_click_off_a_single_click_only_opens_the_card() {
    let bench = bench(8);
    click(&bench.panel, centre_of(&bench, 3), 60);
    tick(600);
    assert!(bench.tapped.borrow().is_empty());
    assert!(bench.pasted.borrow().is_empty());
    assert_eq!(open_one(&bench.panel), Some(3));
}

#[test]
fn with_one_click_off_a_double_click_on_the_image_grid_still_pastes() {
    let bench = bench(6);
    let top = bench.panel.get_list_top();
    bench.panel.set_layout("image".into());
    bench.panel.set_way("grid".into());
    let lines = [0, 1, 2];
    bench.panel.set_grid_lines(VecModel::from_slice(&lines));
    tick(100);
    let at = grid_cell(&bench, top, 1, true);
    click(&bench.panel, at, 60);
    tick(100);
    click(&bench.panel, at, 60);
    tick(600);
    assert!(bench.tapped.borrow().is_empty());
    assert_eq!(*bench.pasted.borrow(), [2]);
}

#[test]
fn with_one_click_on_the_right_arrow_opens_the_card_under_the_pointer() {
    let bench = one_click_bench(8);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(0);
    bench.panel.set_hovered(3);
    press(&bench.panel, slint::platform::Key::RightArrow);
    tick(600);
    assert_eq!(bench.panel.get_current(), 3);
    assert_eq!(open_one(&bench.panel), Some(3));
    assert_eq!(*bench.moved.borrow(), [3]);
    assert!(bench.tapped.borrow().is_empty());
}

#[test]
fn the_right_arrow_opens_the_card_under_the_pointer_even_while_another_is_open() {
    let bench = bench(8);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(0);
    press(&bench.panel, slint::platform::Key::RightArrow);
    tick(600);
    assert_eq!(open_one(&bench.panel), Some(0));
    bench.panel.set_hovered(3);
    press(&bench.panel, slint::platform::Key::RightArrow);
    tick(600);
    assert_eq!(open_one(&bench.panel), Some(3));
    press(&bench.panel, slint::platform::Key::RightArrow);
    tick(600);
    assert_eq!(open_one(&bench.panel), Some(3));
    assert!(
        bench.panel.get_expanded(),
        "a second press widens the same card"
    );
}

#[test]
fn the_right_arrow_with_the_pointer_away_opens_the_card_chosen_by_keys() {
    let bench = one_click_bench(8);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(0);
    press(&bench.panel, slint::platform::Key::DownArrow);
    press(&bench.panel, slint::platform::Key::DownArrow);
    press(&bench.panel, slint::platform::Key::RightArrow);
    tick(600);
    assert_eq!(open_one(&bench.panel), Some(2));
}

#[test]
fn the_right_arrow_moves_the_cursor_before_it_opens_the_card() {
    let bench = one_click_bench(8);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(0);
    bench.panel.set_query("some".into());
    press(&bench.panel, slint::platform::Key::RightArrow);
    tick(600);
    assert_eq!(open_one(&bench.panel), None, "the cursor is not past them");
}

fn wheel_down(panel: &Panel, notches: usize) {
    let at = LogicalPosition::new(200.0, panel.get_list_top() + 200.0);
    let window = panel.window();
    window.dispatch_event(WindowEvent::PointerMoved { position: at });
    for _ in 0..notches {
        window.dispatch_event(WindowEvent::PointerScrolled {
            position: at,
            delta_x: 0.0,
            delta_y: -120.0,
        });
        tick(30);
    }
    tick(600);
}

fn listed_again(panel: &Panel, count: i32) {
    panel.set_current(0);
    crate::app::list_from_the_top(panel);
    let cards = Rc::new(VecModel::from((0..count).map(card).collect::<Vec<_>>()));
    panel.set_cards(cards.into());
}

fn pointer_over_the_list(panel: &Panel) {
    let at = LogicalPosition::new(200.0, panel.get_list_top() + 200.0);
    panel
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: at });
}

#[test]
fn after_the_wheel_the_panel_starts_again_at_the_newest() {
    let bench = bench(40);
    wheel_down(&bench.panel, 25);
    assert!(
        bench.panel.get_scroll_y() < -500.0,
        "the wheel left the list at {}",
        bench.panel.get_scroll_y()
    );
    bench.panel.hide().expect("the panel hides");
    listed_again(&bench.panel, 40);
    bench.panel.invoke_to_the_top();
    bench
        .panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 600.0));
    bench.panel.show().expect("the panel shows");
    pointer_over_the_list(&bench.panel);
    tick(600);
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
    assert!(
        bench.panel.get_gliding(),
        "the wheel's gliding is kept for what comes next"
    );
}

#[test]
fn the_right_arrow_ignores_a_pointer_left_over_from_a_longer_list() {
    let bench = bench(8);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(0);
    bench.panel.set_hovered(6);
    bench
        .panel
        .set_cards(Rc::new(VecModel::from((0..3).map(card).collect::<Vec<_>>())).into());
    press(&bench.panel, slint::platform::Key::RightArrow);
    tick(600);
    assert_eq!(bench.panel.get_current(), 0);
    assert_eq!(open_one(&bench.panel), Some(0));
}

#[test]
fn after_the_wheel_a_new_search_lists_from_the_top() {
    let bench = bench(40);
    wheel_down(&bench.panel, 25);
    listed_again(&bench.panel, 30);
    pointer_over_the_list(&bench.panel);
    tick(600);
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
    assert!(
        bench.panel.get_gliding(),
        "the wheel's gliding is kept for what comes next"
    );
}

fn theme_of(panel: &Panel) -> crate::Theme<'_> {
    panel.global::<crate::Theme>()
}

fn worn_by(theme: &crate::Theme<'_>, light: bool, contrast: bool) {
    let worn = cp_config::palette::palette(
        cp_config::look::Accent::Indigo,
        &cp_config::look::Colors::default(),
        light,
        contrast,
    );
    theme.set_light(light);
    theme.set_contrast(contrast);
    crate::dress::paint(theme, &worn);
}

#[test]
fn the_lines_the_theme_draws_are_the_ones_the_heights_are_counted_with() {
    use crate::face::{KEYS_LINE, LINE, MONO_LINE, NOTE, TILE};
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    assert_eq!(
        (
            theme.get_line_body(),
            theme.get_line_mono(),
            theme.get_line_keys(),
            theme.get_line_note(),
            theme.get_tile_body(),
        ),
        (LINE, MONO_LINE, KEYS_LINE, NOTE, TILE)
    );
}

#[test]
fn each_system_takes_its_own_text_sizes_and_the_same_corners() {
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    let sizes = (
        theme.get_fs_body(),
        theme.get_fs_mono(),
        theme.get_fs_meta(),
        theme.get_fs_caption(),
    );
    let corners = (
        theme.get_radius_card(),
        theme.get_radius_control(),
        theme.get_radius_inset(),
    );
    if cfg!(target_os = "macos") {
        assert_eq!(sizes, (13.0, 12.0, 11.0, 10.0));
    } else {
        assert_eq!(sizes, (14.0, 13.0, 12.0, 12.0));
    }
    assert_eq!(corners, (12.0, 9.0, 8.0));
}

#[test]
fn on_the_dark_of_a_mac_the_window_leaves_its_edge_to_the_system() {
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    for (light, contrast) in [(false, false), (false, true), (true, false), (true, true)] {
        worn_by(&theme, light, contrast);
        let left = cfg!(target_os = "macos") && !light && !contrast;
        let expected = if left {
            theme.get_panel()
        } else {
            theme.get_panel_border()
        };
        assert_eq!(theme.get_window_edge(), expected, "{light} {contrast}");
        let softer = theme.get_focused_edge() != theme.get_accent();
        assert_eq!(softer, !light && !contrast, "{light} {contrast}");
    }
}

#[test]
fn a_marked_card_says_its_text_in_the_inks_of_the_marked_surface() {
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    let colors = cp_config::look::Colors {
        light: cp_config::look::Tokens {
            highlight: Some(0x101010),
            ..Default::default()
        },
        ..Default::default()
    };
    let worn = cp_config::palette::palette(cp_config::look::Accent::Indigo, &colors, true, false);
    crate::dress::paint(&theme, &worn);
    assert_ne!(theme.get_on_lit().body, theme.get_on_card().body);
    assert_eq!(theme.get_body(), theme.get_on_card().body);
    assert_eq!(theme.get_grip_hover(), theme.get_on_panel().muted);
}

#[test]
fn a_hovered_control_covers_what_lies_under_it_with_a_chosen_colour() {
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    for light in [true, false] {
        worn_by(&theme, light, false);
        assert_eq!(theme.get_field_hover().alpha(), 255);
    }
    let colors = cp_config::look::Colors {
        dark: cp_config::look::Tokens {
            highlight: Some(0xFFE08A),
            ..Default::default()
        },
        ..Default::default()
    };
    let worn = cp_config::palette::palette(cp_config::look::Accent::Indigo, &colors, false, false);
    crate::dress::paint(&theme, &worn);
    assert!(theme.get_hover().alpha() < 255);
    assert_eq!(theme.get_field_hover().alpha(), 255);
    assert_eq!(theme.get_field_hover(), theme.get_row_hover());
}

#[test]
fn the_whole_edge_of_the_chosen_card_is_the_accent_only_with_contrast() {
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    worn_by(&theme, true, false);
    let rim = theme.get_lit_shades();
    assert_ne!(rim.rim_top, rim.rim_low);
    let swatch_edge = theme.get_selected_edge();
    worn_by(&theme, true, true);
    let rim = theme.get_lit_shades();
    assert_eq!(
        [rim.rim_top, rim.rim_mid, rim.rim_low],
        [theme.get_accent(); 3]
    );
    assert_eq!(
        theme.get_selected_edge(),
        swatch_edge,
        "contrast leaves the swatch and chip borders alone"
    );
}

#[test]
fn contrast_darkens_the_text_outlines_the_cards_and_thickens_the_type() {
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    worn_by(&theme, true, false);
    let (body, edge, weight, mid, bar, light_body) = (
        theme.get_body(),
        theme.get_card_edge(),
        theme.get_fw_title(),
        theme.get_fw_mid(),
        theme.get_lit_bar(),
        theme.get_fw_body(),
    );
    assert_eq!((light_body, mid, weight), (400, 500, 600));
    assert_eq!(bar, 3.0);

    worn_by(&theme, true, true);
    assert_ne!(theme.get_body(), body);
    assert_ne!(theme.get_card_edge(), edge, "the outline gets darker");
    assert_eq!(theme.get_fw_body(), 500);
    assert_eq!(theme.get_fw_mid(), 600);
    assert_eq!(theme.get_fw_title(), 700);
    assert_eq!(theme.get_lit_bar(), 4.0);
}

#[test]
fn the_gap_between_rows_follows_listing() {
    let bench = bench(1);
    let theme = theme_of(&bench.panel);
    theme.set_listing(false);
    assert_eq!(theme.get_row_gap(), 6.0);
    theme.set_listing(true);
    assert_eq!(theme.get_row_gap(), 2.0);
    assert_eq!(theme.get_row_listed(), 32.0);
}

use crate::odd;

const AREAS: [(f64, f64); 2] = [(1920.0, 1032.0), (1366.0, 728.0)];

const TEXT_SIZES: [cp_config::TextSize; 4] = [
    cp_config::TextSize::Small,
    cp_config::TextSize::Normal,
    cp_config::TextSize::Large,
    cp_config::TextSize::Larger,
];

const DENSITIES: [cp_config::Density; 4] = [
    cp_config::Density::Compact,
    cp_config::Density::Normal,
    cp_config::Density::Comfortable,
    cp_config::Density::List,
];

const KINDS: [cp_core::kind::Kind; 4] = [
    cp_core::kind::Kind::Text,
    cp_core::kind::Kind::Link,
    cp_core::kind::Kind::Json,
    cp_core::kind::Kind::File,
];

fn odd_cards(density: cp_config::Density) -> Vec<Card> {
    let mut id = 0;
    let mut cards = Vec::new();
    for kind in KINDS {
        for (_, text) in odd::texts() {
            id += 1;
            let row = cp_store::Listed {
                id,
                modified_at: 1_000_000,
                created_at: 1_000_000,
                kind: Some(kind),
                preview: text,
                app: Some("Mail".into()),
                label: None,
                color: 0,
                thumb_path: None,
                paste_count: 2,
                last_used_at: None,
                broken_since: None,
                pinned: id % 7 == 0,
                group: String::new(),
                files: None,
                snippet: None,
            };
            let mut card = crate::view::card_of(&row, 2_000_000, None, density.shut_lines());
            card.shut_px = if density.lists() { 32.0 } else { SHUT };
            card.open_px = OPEN;
            cards.push(card);
        }
    }
    cards
}

fn dressed_bench(
    size: cp_config::PanelSize,
    density: cp_config::Density,
    contrast: bool,
    light: bool,
) -> Bench {
    let bench = bench(0);
    let theme = theme_of(&bench.panel);
    worn_by(&theme, light, contrast);
    theme.set_listing(density.lists());
    let (width, height) = size.wanted();
    theme.set_wanted_width(width);
    theme.set_wanted_height(height.unwrap_or(0.0));
    bench.cards.set_vec(odd_cards(density));
    tick(300);
    bench
}

fn failures_of_the_fit(
    bench: &Bench,
    size: cp_config::PanelSize,
    label: &str,
    failed: &mut Vec<String>,
) {
    let theme = theme_of(&bench.panel);
    let wanted = size.wanted();
    for area in AREAS {
        for text in TEXT_SIZES {
            let zoom = text.zoom();
            let (width, height) =
                crate::sizing::fitted((wanted.0, wanted.1.unwrap_or(0.0)), zoom, area);
            let (shown_width, shown_height) = (f64::from(width * zoom), f64::from(height * zoom));
            let fits = width > 0.0
                && height > 0.0
                && shown_width <= area.0 - 16.0 + 1e-3
                && shown_height <= area.1 - 16.0 + 1e-3
                && (wanted.1.is_some() || (shown_height - (area.1 - 16.0)).abs() < 1e-2);
            if !fits {
                failed.push(format!(
                    "{label} {area:?} {text:?}: {shown_width} x {shown_height}"
                ));
            }
            theme.set_zoom(zoom);
            theme.set_width(width);
            theme.set_height(height);
            bench
                .panel
                .window()
                .set_size(slint::LogicalSize::new(width, height));
            tick(50);
            if !bench.panel.get_viewport_height().is_finite() {
                failed.push(format!("{label} {area:?} {text:?}: no viewport"));
            }
        }
    }
}

fn failures_of_the_theme(
    bench: &Bench,
    density: cp_config::Density,
    contrast: bool,
    label: &str,
    failed: &mut Vec<String>,
) {
    let theme = theme_of(&bench.panel);
    let (listing, lit, edge, accent) = (
        theme.get_row_gap(),
        theme.get_lit_shades(),
        theme.get_card_edge(),
        theme.get_accent(),
    );
    let weights = (
        theme.get_fw_body(),
        theme.get_fw_mid(),
        theme.get_fw_title(),
    );
    let body = theme.get_body();
    let light = theme.get_light();
    worn_by(&theme, light, !contrast);
    let other_body = theme.get_body();
    worn_by(&theme, light, contrast);
    let checks = [
        (
            listing == if density.lists() { 2.0 } else { 6.0 },
            "row-gap",
        ),
        (theme.get_row_listed() == 32.0, "row-listed"),
        (
            (lit.rim_low == accent) == contrast,
            "the edge of the chosen card",
        ),
        (theme.get_outlined() == contrast, "outlined"),
        (edge.alpha() == 255, "card-edge"),
        (
            weights
                == if contrast {
                    (500, 600, 700)
                } else {
                    (400, 500, 600)
                },
            "weights",
        ),
        (body != other_body, "body"),
        (
            bench.cards.row_count() == KINDS.len() * odd::texts().len(),
            "cards",
        ),
    ];
    for (held, what) in checks {
        if !held {
            failed.push(format!("{label}: {what}"));
        }
    }
}

fn every_look_of(size: cp_config::PanelSize) -> Vec<String> {
    let mut failed = Vec::new();
    for density in DENSITIES {
        for contrast in [false, true] {
            for light in [false, true] {
                let label = format!("{size:?} {density:?} contrast={contrast} light={light}");
                let bench = dressed_bench(size, density, contrast, light);
                failures_of_the_theme(&bench, density, contrast, &label, &mut failed);
                failures_of_the_fit(&bench, size, &label, &mut failed);
            }
        }
    }
    failed
}

#[test]
fn a_normal_panel_holds_odd_cards_in_every_density_contrast_and_light() {
    let failed = every_look_of(cp_config::PanelSize::Normal);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_large_panel_holds_odd_cards_in_every_density_contrast_and_light() {
    let failed = every_look_of(cp_config::PanelSize::Large);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_tall_panel_holds_odd_cards_in_every_density_contrast_and_light() {
    let failed = every_look_of(cp_config::PanelSize::Tall);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_history_in_an_unreachable_folder_ends_with_the_away_code_and_keeps_the_folder_out_of_the_log()
{
    let dir = PathBuf::from("E:/Llavero/CoPanda");
    let failed = history_in(Some(cp_core::elsewhere::Lives::Unreachable(dir.clone())))
        .expect_err("an unreachable folder cannot hold the history");
    assert_eq!(failed.code, cp_core::elsewhere::ENDS_WHILE_AWAY);
    assert_eq!(failed.trouble, Trouble::Unreachable);
    assert!(!failed.said.contains("Llavero"), "{}", failed.said);
}

#[test]
fn the_away_code_is_neither_a_clean_end_nor_a_failed_start() {
    assert_ne!(cp_core::elsewhere::ENDS_WHILE_AWAY, 0);
    assert_ne!(cp_core::elsewhere::ENDS_WHILE_AWAY, 1);
}

#[test]
fn a_history_in_a_reachable_folder_is_the_database_inside_it() {
    let dir = PathBuf::from("D:/Datos/CoPanda");
    let expected = dir.join("history.db");
    assert_eq!(
        history_in(Some(cp_core::elsewhere::Lives::Chosen(dir.clone()))),
        Ok(expected.clone())
    );
    assert_eq!(
        history_in(Some(cp_core::elsewhere::Lives::Usual(dir))),
        Ok(expected)
    );
}

#[test]
fn a_history_without_any_folder_found_is_a_failed_start() {
    let failed = history_in(None).expect_err("no folder, no history");
    assert_eq!(failed.code, 1);
    assert_eq!(failed.trouble, Trouble::Unstarted);
}

use slint::platform::Key;

type Widened = (Bench, Rc<RefCell<Vec<i32>>>, Rc<RefCell<u32>>);

fn widen_bench(count: i32, one_click: bool) -> Widened {
    let bench = bench(count);
    bench.panel.set_one_click(one_click);
    let widened = Rc::new(RefCell::new(Vec::new()));
    let seen = widened.clone();
    bench
        .panel
        .on_widen(move |index| seen.borrow_mut().push(index));
    let dismissed = Rc::new(RefCell::new(0u32));
    let counted = dismissed.clone();
    bench.panel.on_dismiss(move || *counted.borrow_mut() += 1);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(2);
    tick(100);
    (bench, widened, dismissed)
}

fn stage(panel: &Panel) -> (bool, bool) {
    (panel.get_opened(), panel.get_expanded())
}

#[test]
fn the_right_arrow_opens_then_widens_then_does_nothing_more() {
    for one_click in [true, false] {
        let (bench, widened, _) = widen_bench(6, one_click);
        press(&bench.panel, Key::RightArrow);
        assert_eq!(stage(&bench.panel), (true, false), "one_click {one_click}");
        assert!(widened.borrow().is_empty());
        press(&bench.panel, Key::RightArrow);
        assert_eq!(stage(&bench.panel), (true, true), "one_click {one_click}");
        assert_eq!(*widened.borrow(), [2]);
        press(&bench.panel, Key::RightArrow);
        assert_eq!(stage(&bench.panel), (true, true), "one_click {one_click}");
        assert_eq!(*widened.borrow(), [2], "a third press does nothing");
        assert_eq!(bench.panel.get_current(), 2);
    }
}

#[test]
fn the_left_arrow_steps_back_one_stage_at_a_time() {
    for one_click in [true, false] {
        let (bench, _, dismissed) = widen_bench(6, one_click);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::LeftArrow);
        assert_eq!(stage(&bench.panel), (true, false), "one_click {one_click}");
        press(&bench.panel, Key::LeftArrow);
        assert_eq!(stage(&bench.panel), (false, false), "one_click {one_click}");
        assert_eq!(*dismissed.borrow(), 0);
        assert_eq!(bench.panel.get_current(), 2);
    }
}

#[test]
fn the_left_arrow_in_the_plain_list_is_left_to_the_search_box() {
    for one_click in [true, false] {
        let (bench, widened, dismissed) = widen_bench(6, one_click);
        bench.moved.borrow_mut().clear();
        press(&bench.panel, Key::LeftArrow);
        assert_eq!(stage(&bench.panel), (false, false), "one_click {one_click}");
        assert_eq!(bench.panel.get_current(), 2);
        assert!(bench.moved.borrow().is_empty(), "nothing moved");
        assert!(widened.borrow().is_empty());
        assert_eq!(*dismissed.borrow(), 0);
    }
}

#[test]
fn escape_from_open_or_widened_goes_back_to_the_list_without_dismissing() {
    for one_click in [true, false] {
        for presses in [1, 2] {
            let (bench, _, dismissed) = widen_bench(6, one_click);
            for _ in 0..presses {
                press(&bench.panel, Key::RightArrow);
            }
            press(&bench.panel, Key::Escape);
            assert_eq!(
                stage(&bench.panel),
                (false, false),
                "one_click {one_click}, {presses} presses"
            );
            assert_eq!(*dismissed.borrow(), 0);
            press(&bench.panel, Key::Escape);
            assert_eq!(*dismissed.borrow(), 1, "from the list it dismisses");
        }
    }
}

#[test]
fn enter_pastes_the_current_card_in_every_stage() {
    for one_click in [true, false] {
        let (bench, _, _) = widen_bench(6, one_click);
        press(&bench.panel, Key::Return);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::Return);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::Return);
        assert_eq!(*bench.pasted.borrow(), [2, 2, 2], "one_click {one_click}");
    }
}

#[test]
fn the_card_under_the_pointer_does_not_take_enter_while_widened() {
    for one_click in [true, false] {
        let (bench, _, _) = widen_bench(6, one_click);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::RightArrow);
        bench.panel.set_hovered(4);
        press(&bench.panel, Key::Return);
        assert_eq!(*bench.pasted.borrow(), [2], "one_click {one_click}");
        assert_eq!(bench.panel.get_current(), 2);
    }
}

#[test]
fn up_and_down_while_widened_change_the_card_and_widen_again() {
    for one_click in [true, false] {
        let (bench, widened, _) = widen_bench(6, one_click);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::DownArrow);
        assert_eq!(bench.panel.get_current(), 3);
        assert!(bench.panel.get_expanded());
        press(&bench.panel, Key::UpArrow);
        press(&bench.panel, Key::UpArrow);
        assert_eq!(bench.panel.get_current(), 1);
        assert!(bench.panel.get_expanded());
        assert_eq!(*widened.borrow(), [2, 3, 2, 1], "one_click {one_click}");
    }
}

#[test]
fn up_and_down_at_the_ends_stay_put_and_widen_nothing() {
    for one_click in [true, false] {
        let (bench, widened, _) = widen_bench(4, one_click);
        bench.panel.set_current(3);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::RightArrow);
        assert_eq!(*widened.borrow(), [3]);
        press(&bench.panel, Key::DownArrow);
        assert_eq!(bench.panel.get_current(), 3);
        assert_eq!(*widened.borrow(), [3], "no new widen past the end");
        assert!(bench.panel.get_expanded());

        let (bench, widened, _) = widen_bench(4, one_click);
        bench.panel.set_current(0);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::RightArrow);
        press(&bench.panel, Key::UpArrow);
        assert_eq!(bench.panel.get_current(), 0);
        assert_eq!(*widened.borrow(), [0]);
        assert!(bench.panel.get_expanded());
    }
}

#[test]
fn page_keys_while_widened_keep_the_stage() {
    let (bench, widened, _) = widen_bench(6, true);
    press(&bench.panel, Key::RightArrow);
    press(&bench.panel, Key::RightArrow);
    press(&bench.panel, Key::PageDown);
    press(&bench.panel, Key::PageUp);
    assert_eq!(stage(&bench.panel), (true, true));
    assert_eq!(bench.panel.get_current(), 2);
    assert_eq!(*widened.borrow(), [2]);
}

#[test]
fn the_card_buttons_open_widen_and_fold_back() {
    for one_click in [true, false] {
        let (bench, widened, _) = widen_bench(6, one_click);
        bench.panel.invoke_unfold_at(4);
        assert_eq!(bench.panel.get_current(), 4);
        assert_eq!(stage(&bench.panel), (true, false), "one_click {one_click}");
        bench.panel.invoke_unfold_at(4);
        assert_eq!(stage(&bench.panel), (true, true));
        assert_eq!(*widened.borrow(), [4]);
        bench.panel.invoke_fold_back();
        assert_eq!(stage(&bench.panel), (true, false));
        bench.panel.invoke_fold_back();
        assert_eq!(stage(&bench.panel), (false, false));
        bench.panel.invoke_unfold_at(99);
        assert_eq!(
            stage(&bench.panel),
            (false, false),
            "out of range is ignored"
        );
    }
}

#[test]
fn settled_fires_when_the_stage_or_the_card_changes() {
    let (bench, _, _) = widen_bench(6, true);
    let settled = Rc::new(RefCell::new(0u32));
    let counted = settled.clone();
    bench.panel.on_settled(move || *counted.borrow_mut() += 1);
    press(&bench.panel, Key::RightArrow);
    tick(50);
    let after_open = *settled.borrow();
    assert!(after_open > 0, "opening settles");
    press(&bench.panel, Key::RightArrow);
    tick(50);
    assert!(*settled.borrow() > after_open, "widening settles");
    let after_widen = *settled.borrow();
    press(&bench.panel, Key::DownArrow);
    tick(50);
    assert!(*settled.borrow() > after_widen, "a new card settles");
}

#[test]
fn on_the_image_grid_the_right_arrow_widens_straight_away() {
    let (bench, top) = grid_bench(6);
    let _ = top;
    let widened = Rc::new(RefCell::new(Vec::new()));
    let seen = widened.clone();
    bench
        .panel
        .on_widen(move |index| seen.borrow_mut().push(index));
    bench.panel.invoke_focus_search();
    bench.panel.set_current(3);
    tick(100);
    press(&bench.panel, Key::RightArrow);
    assert!(bench.panel.get_expanded());
    assert_eq!(*widened.borrow(), [3]);
    press(&bench.panel, Key::Escape);
    assert!(!bench.panel.get_expanded());
    assert!(!bench.panel.get_opened());
}

#[test]
fn a_shut_link_card_in_the_links_list_still_shows_its_domain() {
    let bench = bench(0);
    bench.panel.set_layout("link".into());
    bench.cards.push(Card {
        id: 7,
        kind: "link".into(),
        face: "link".into(),
        title: "A page".into(),
        link_domain: "github.com".into(),
        link_path: "/rgdevment/panda".into(),
        shut_px: SHUT,
        open_px: OPEN,
        heads_group: true,
        group_said: "Hoy".into(),
        ..Default::default()
    });
    tick(600);
    let domain = i_slint_backend_testing::ElementHandle::find_by_accessible_label(
        &bench.panel,
        "github.com",
    )
    .count();
    assert!(domain >= 1, "the domain is drawn on the card");
}

fn headed_bench(count: i32) -> Bench {
    let bench = one_click_bench(count);
    bench.panel.on_heading_at(|scroll| {
        if scroll > 0.0 {
            "github.com".into()
        } else {
            Default::default()
        }
    });
    bench.panel.on_heading_push(|_| 0.0);
    bench.panel.set_scroll_y(-150.0);
    tick(300);
    bench
}

fn on_the_heading(bench: &Bench) -> LogicalPosition {
    LogicalPosition::new(200.0, bench.panel.get_list_top() + HEAD / 2.0)
}

#[test]
fn with_one_click_on_a_click_on_the_fixed_heading_pastes_nothing_under_it() {
    let bench = headed_bench(12);
    click(&bench.panel, on_the_heading(&bench), 60);
    tick(600);
    assert!(
        bench.tapped.borrow().is_empty(),
        "{:?}",
        bench.tapped.borrow()
    );
    assert!(bench.pasted.borrow().is_empty());
}

#[test]
fn the_wheel_over_the_fixed_heading_still_scrolls_the_list() {
    let bench = headed_bench(12);
    let before = bench.panel.get_scroll_y();
    bench
        .panel
        .window()
        .dispatch_event(WindowEvent::PointerScrolled {
            position: on_the_heading(&bench),
            delta_x: 0.0,
            delta_y: -40.0,
        });
    tick(300);
    assert!(
        bench.panel.get_scroll_y() < before,
        "the list stayed at {before}"
    );
}

#[test]
fn tab_or_enter_takes_the_suggested_kind_instead_of_moving_or_pasting() {
    for key in [slint::platform::Key::Tab, slint::platform::Key::Return] {
        let bench = bench(6);
        let searched = Rc::new(RefCell::new(Vec::new()));
        let heard = searched.clone();
        bench
            .panel
            .on_search(move |query| heard.borrow_mut().push(query.to_string()));
        bench.panel.invoke_focus_search();
        bench.panel.set_current(2);
        bench.panel.set_query("conf #en".into());
        bench.panel.set_kind_ready(true);
        press(&bench.panel, key);
        assert_eq!(*searched.borrow(), ["conf #en "], "{key:?}");
        assert!(bench.pasted.borrow().is_empty(), "{key:?}");
        assert_eq!(bench.panel.get_current(), 2, "{key:?}");
    }
}

#[test]
fn without_a_suggestion_enter_still_pastes() {
    let bench = bench(6);
    bench.panel.invoke_focus_search();
    bench.panel.set_current(1);
    bench.panel.set_query("#loquesea".into());
    bench.panel.set_kind_ready(false);
    press(&bench.panel, slint::platform::Key::Return);
    assert_eq!(*bench.pasted.borrow(), [1]);
}

fn press_with_control(panel: &Panel, letter: &str) {
    let window = panel.window();
    let control: slint::SharedString = slint::platform::Key::Control.into();
    window.dispatch_event(WindowEvent::KeyPressed {
        text: control.clone(),
    });
    window.dispatch_event(WindowEvent::KeyPressed {
        text: letter.into(),
    });
    window.dispatch_event(WindowEvent::KeyReleased {
        text: letter.into(),
    });
    window.dispatch_event(WindowEvent::KeyReleased { text: control });
}

fn pins_of(bench: &Bench, badge: &str) -> Vec<(i32, bool)> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let kept = seen.clone();
    bench
        .panel
        .on_pin(move |id, on| kept.borrow_mut().push((id, on)));
    bench.cards.set_row_data(
        2,
        Card {
            badge: badge.into(),
            ..bench.cards.row_data(2).expect("a row")
        },
    );
    bench.panel.invoke_focus_search();
    bench.panel.set_current(2);
    press_with_control(&bench.panel, "p");
    tick(100);
    seen.take()
}

#[test]
fn control_p_pins_the_card() {
    let bench = bench(6);
    assert_eq!(pins_of(&bench, ""), [(2, true)]);
}

#[test]
fn control_p_pins_a_private_card_too() {
    let bench = bench(6);
    assert_eq!(pins_of(&bench, "PRIVATE · 11 h"), [(2, true)]);
}

#[test]
fn the_bubble_is_born_without_a_title_bar_on_macos_and_never_active() {
    let quiet = born(WindowAttributes::default(), true);
    assert!(!quiet.active);
    assert_eq!(quiet.decorations, !cfg!(target_os = "macos"));
}

#[test]
fn any_other_window_is_born_as_it_was_asked_for() {
    let asked = WindowAttributes::default();
    let made = born(asked.clone(), false);
    assert_eq!(
        (made.active, made.decorations),
        (asked.active, asked.decorations)
    );
}
