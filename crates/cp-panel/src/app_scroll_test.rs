use super::tests::{Bench, bench_of, tick};
use super::*;
use crate::wheel::{frames, knob, notch, one, point};
use i_slint_backend_testing::ElementHandle;
use slint::LogicalPosition;
use slint::platform::{Key, PointerEventButton, WindowEvent};

fn mixed_text(at: i64) -> String {
    match at % 6 {
        0 => format!("{{\"id\": {at}, \"name\": \"one\", \"tags\": [1, 2]}}"),
        1 => format!("https://www.example.com/articles/{at}"),
        2 => format!("fn item_{at}() -> u32 {{\n    let total = 0;\n    total\n}}"),
        3 => format!("#C{:05X}", at),
        4 => format!(
            "clip {at} {}",
            "with many more words than fit in one line ".repeat(4)
        ),
        _ => format!("clip {at}"),
    }
}

fn mixed(count: i64) -> Bench {
    let bench = bench_of(count, false, mixed_text);
    bench.panel.set_total(i32::try_from(count).unwrap());
    bench
}

fn pictures(count: i64) -> Bench {
    let bench = bench_of(0, false, |_| String::new());
    let store = Store::open(&bench.db).expect("another hand on the store");
    for at in 0..count {
        let item = cp_core::item::Item {
            kind: Some(Kind::Image),
            formats: vec![cp_core::item::Format {
                id: "public.png".into(),
                payload: cp_core::item::Payload::Inline(at.to_le_bytes().to_vec()),
            }],
        };
        store
            .insert_item(&format!("picture {at}"), &item, "", at)
            .expect("a picture");
    }
    bench.app.choose_chip("image");
    bench.panel.set_total(i32::try_from(count).unwrap());
    frames(60);
    bench
}

fn over_the_list(panel: &Panel) -> LogicalPosition {
    LogicalPosition::new(
        200.0,
        one(panel, "Rail::grip").absolute_position().y + 200.0,
    )
}

fn on_the_rail(panel: &Panel, y: f32) -> LogicalPosition {
    let corner = one(panel, "Rail::grip").absolute_position();
    LogicalPosition::new(corner.x + 9.0, corner.y + y)
}

fn press(panel: &Panel, at: LogicalPosition, down: bool) {
    let button = PointerEventButton::Left;
    panel.window().dispatch_event(if down {
        WindowEvent::PointerPressed {
            position: at,
            button,
        }
    } else {
        WindowEvent::PointerReleased {
            position: at,
            button,
        }
    });
}

fn hold(panel: &Panel, y: f32) {
    point(panel, on_the_rail(panel, y));
    press(panel, on_the_rail(panel, y), true);
}

fn middle(panel: &Panel) -> f32 {
    let (top, tall, _) = knob(panel);
    top + tall / 2.0
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 1.0
}

fn standing_now(bench: &Bench, grid: bool) -> f32 {
    let (top, tall, rail) = knob(&bench.panel);
    let share = top / (rail - tall);
    let state = bench.app.state.borrow();
    let rows = state.rows.as_ref().expect("rows");
    rows.aim(grid, share, rail, bench.panel.get_total()).top
}

#[test]
fn the_knob_never_goes_back_while_the_wheel_goes_down_a_mixed_list() {
    let bench = mixed(512);
    let at = over_the_list(&bench.panel);
    point(&bench.panel, at);
    let mut before = 0.0;
    let mut still = 0;
    while still < 5 {
        let left = bench.panel.get_scroll_y();
        notch(&bench.panel, at, -240.0);
        for _ in 0..20 {
            tick(10);
            let now = knob(&bench.panel).0;
            assert!(now >= before - 0.01, "from {before} back to {now}");
            before = now;
        }
        still = if bench.panel.get_scroll_y() == left {
            still + 1
        } else {
            0
        };
    }
    let (top, tall, rail) = knob(&bench.panel);
    assert!(
        near(top + tall, rail),
        "it ends at {} of {rail}",
        top + tall
    );
    assert_eq!(bench.panel.get_last_seen(), 511);
}

#[test]
fn the_knob_stays_under_the_pointer_from_end_to_end_of_a_mixed_list() {
    let bench = mixed(512);
    hold(&bench.panel, 15.0);
    let rail = knob(&bench.panel).2;
    let mut y = 15.0;
    while y < rail - 15.0 {
        y = (y + 23.0).min(rail - 15.0);
        point(&bench.panel, on_the_rail(&bench.panel, y));
        assert!(
            near(middle(&bench.panel), y),
            "at {y} it is at {}",
            middle(&bench.panel)
        );
        frames(6);
    }
    frames(40);
    assert_eq!(bench.panel.get_last_seen(), 511);
    for y in [300.0, 120.0, 260.0] {
        point(&bench.panel, on_the_rail(&bench.panel, y));
        frames(40);
    }
    press(&bench.panel, on_the_rail(&bench.panel, 260.0), false);
    frames(40);
    assert!(
        near(middle(&bench.panel), 260.0),
        "let go at 260, it is at {}",
        middle(&bench.panel)
    );
    point(&bench.panel, on_the_rail(&bench.panel, 260.0));
    hold(&bench.panel, 260.0);
    point(&bench.panel, on_the_rail(&bench.panel, -300.0));
    frames(40);
    assert_eq!(bench.panel.get_scroll_y(), 0.0);
}

#[test]
fn pressing_the_rail_away_from_the_knob_brings_it_there() {
    for count in [30, 512] {
        let bench = mixed(count);
        let tall = knob(&bench.panel).1;
        let to = tall + 100.0;
        hold(&bench.panel, to);
        press(&bench.panel, on_the_rail(&bench.panel, to), false);
        frames(40);
        assert!(
            near(middle(&bench.panel), to),
            "{count}: {} for {to}",
            middle(&bench.panel)
        );
    }
}

#[test]
fn a_list_that_fits_has_no_knob() {
    let bench = mixed(3);
    assert_eq!(one(&bench.panel, "Rail::knob").computed_opacity(), 0.0);
}

#[test]
fn a_mac_shows_the_knob_only_while_it_moves_and_elsewhere_it_waits_thin() {
    let bench = mixed(200);
    frames(100);
    let resting = one(&bench.panel, "Rail::knob");
    if bench.panel.global::<crate::Theme>().get_apple() {
        assert_eq!(resting.computed_opacity(), 0.0);
        let at = over_the_list(&bench.panel);
        point(&bench.panel, at);
        notch(&bench.panel, at, -60.0);
        frames(40);
        assert_eq!(resting.computed_opacity(), 1.0);
        frames(100);
        assert_eq!(resting.computed_opacity(), 0.0);
    } else {
        assert_eq!(resting.computed_opacity(), 1.0);
        assert_eq!(resting.size().width, 2.0);
    }
    point(&bench.panel, on_the_rail(&bench.panel, 200.0));
    frames(20);
    assert_eq!(resting.computed_opacity(), 1.0);
    assert_eq!(resting.size().width, 6.0);
}

#[test]
fn the_image_grid_moves_its_knob_with_the_wheel_and_the_pointer() {
    let bench = pictures(301);
    let at = over_the_list(&bench.panel);
    point(&bench.panel, at);
    let mut before = 0.0;
    for _ in 0..40 {
        notch(&bench.panel, at, -240.0);
        for _ in 0..10 {
            tick(10);
            let now = knob(&bench.panel).0;
            assert!(now >= before - 0.01, "from {before} back to {now}");
            before = now;
        }
    }
    assert!(before > 40.0, "the wheel left it at {before}");
    let rail = knob(&bench.panel).2;
    hold(&bench.panel, middle(&bench.panel));
    point(&bench.panel, on_the_rail(&bench.panel, rail + 100.0));
    frames(60);
    press(&bench.panel, on_the_rail(&bench.panel, rail + 100.0), false);
    frames(40);
    let (top, tall, rail) = knob(&bench.panel);
    assert!(
        near(top + tall, rail),
        "it ends at {} of {rail}",
        top + tall
    );
}

#[test]
fn the_arrows_keep_the_chosen_picture_in_sight() {
    let bench = pictures(45);
    bench.panel.invoke_focus_search();
    let cell = bench.panel.global::<crate::Theme>().get_cell();
    let rail = knob(&bench.panel).2;
    for key in [Key::DownArrow, Key::UpArrow] {
        for _ in 0..30 {
            let text: slint::SharedString = key.into();
            bench
                .panel
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text });
            frames(3);
            let line = (bench.panel.get_current() / 2) as f32;
            let top = line * cell - standing_now(&bench, true);
            assert!(
                top > -1.0 && top + cell < rail + 1.0,
                "{} stands at {top} of {rail}",
                bench.panel.get_current()
            );
        }
    }
    assert_eq!(bench.panel.get_current(), 0);
}

#[test]
fn both_columns_are_as_wide_whichever_picture_is_chosen() {
    let bench = pictures(7);
    for chosen in 0..7 {
        bench.panel.set_current(chosen);
        frames(3);
        let widths: Vec<f32> = ElementHandle::find_by_element_type_name(&bench.panel, "GridCell")
            .map(|cell| cell.size().width)
            .collect();
        assert!(widths.len() > 3, "{widths:?}");
        assert!(widths.iter().all(|wide| *wide == widths[0]), "{widths:?}");
    }
}
