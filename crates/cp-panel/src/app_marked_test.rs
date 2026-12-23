use super::tests::{Bench, bench_of, tick, written};
use super::*;
use slint::SharedString;
use slint::platform::{Key, WindowEvent};
use std::cell::Cell;

type Heard = Rc<RefCell<Vec<(&'static str, i64)>>>;
pub type Stroke = (&'static str, Vec<Key>, SharedString);

fn bench() -> Bench {
    let bench = bench_of(5, false, |at| format!("clip {at}"));
    bench.panel.invoke_focus_search();
    bench
}

pub fn press(panel: &Panel, held: &[Key], text: &SharedString) {
    let window = panel.window();
    for key in held {
        let text = SharedString::from(*key);
        window.dispatch_event(WindowEvent::KeyPressed { text });
    }
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text: text.clone() });
    for key in held {
        let text = SharedString::from(*key);
        window.dispatch_event(WindowEvent::KeyReleased { text });
    }
}

fn apple(panel: &Panel) -> bool {
    panel.global::<crate::Theme>().get_apple()
}

pub fn removing(panel: &Panel) -> Stroke {
    if apple(panel) {
        ("remove", vec![Key::Control], Key::Backspace.into())
    } else {
        ("remove", vec![], Key::Delete.into())
    }
}

pub fn to_the_edge(panel: &Panel, key: Key) {
    if apple(panel) {
        let arrow = if key == Key::Home {
            Key::LeftArrow
        } else {
            Key::RightArrow
        };
        press(panel, &[Key::Control], &arrow.into());
    } else {
        press(panel, &[], &key.into());
    }
}

fn tagging(panel: &Panel) -> Stroke {
    let text = if apple(panel) { "3" } else { "t" };
    ("tags", vec![Key::Control], text.into())
}

fn strokes(panel: &Panel) -> Vec<Stroke> {
    vec![
        removing(panel),
        ("pin", vec![Key::Control], "p".into()),
        ("open", vec![Key::Control], "o".into()),
        ("name", vec![], Key::F2.into()),
        ("name", vec![Key::Control], "e".into()),
        tagging(panel),
    ]
}

fn listening(panel: &Panel) -> Heard {
    let heard = Heard::default();
    let told = heard.clone();
    panel.on_remove(move |id| told.borrow_mut().push(("remove", i64::from(id))));
    let told = heard.clone();
    panel.on_pin(move |id, _| told.borrow_mut().push(("pin", i64::from(id))));
    let told = heard.clone();
    panel.on_open_asked(move |id| told.borrow_mut().push(("open", i64::from(id))));
    let told = heard.clone();
    panel.on_ask_tags(move |id| told.borrow_mut().push(("tags", i64::from(id))));
    heard
}

fn heard_from(bench: &Bench, (_, held, text): &Stroke) -> Vec<(&'static str, i64)> {
    let heard = listening(&bench.panel);
    press(&bench.panel, held, text);
    let naming = bench.panel.get_naming();
    if naming != -1 {
        heard.borrow_mut().push(("name", i64::from(naming)));
    }
    heard.take()
}

fn id_of(bench: &Bench, at: i32) -> i64 {
    id_at(&bench.panel, at).expect("a card")
}

fn alive(bench: &Bench, id: i64) -> bool {
    let store = bench.app.state.borrow().store.clone();
    store.item(id).expect("a read").is_some()
}

fn span_of(bench: &Bench, at: usize) -> (f32, f32) {
    let state = bench.app.state.borrow();
    let rows = state.rows.as_ref().expect("rows");
    rows.span_of(at).expect("a span")
}

fn top_of(bench: &Bench, at: usize) -> f32 {
    span_of(bench, at).0
}

fn height_of(bench: &Bench, at: usize) -> f32 {
    span_of(bench, at).1
}

fn strokes_here() -> Vec<Stroke> {
    strokes(&bench().panel)
}

#[test]
fn a_key_acts_on_the_card_marked_by_the_pointer() {
    for stroke in strokes_here() {
        let bench = bench();
        bench.panel.set_hovered(3);
        let marked = id_of(&bench, 3);
        assert_eq!(heard_from(&bench, &stroke), [(stroke.0, marked)]);
        assert_eq!(bench.panel.get_current(), 3, "{stroke:?}");
        assert_eq!(bench.panel.get_marked(), 3, "{stroke:?}");
    }
}

#[test]
fn a_key_with_the_pointer_away_acts_on_the_card_chosen_by_keys() {
    for stroke in strokes_here() {
        let bench = bench();
        bench.panel.set_current(2);
        let chosen = id_of(&bench, 2);
        assert_eq!(heard_from(&bench, &stroke), [(stroke.0, chosen)]);
        assert_eq!(bench.panel.get_current(), 2, "{stroke:?}");
    }
}

#[test]
fn a_letter_works_the_same_with_caps_lock_on() {
    for (name, held, text) in strokes_here() {
        let bench = bench();
        let first = id_of(&bench, 0);
        let capital = (name, held, text.to_uppercase().into());
        assert_eq!(heard_from(&bench, &capital), [(name, first)]);
    }
}

#[test]
fn the_kinds_open_with_caps_lock_on() {
    for letter in ["g", "G", "t", "T"] {
        let bench = bench();
        let asked = Rc::new(Cell::new(false));
        let told = asked.clone();
        bench.panel.on_ask_kinds(move || told.set(true));
        press(&bench.panel, &[Key::Alt], &letter.into());
        assert!(asked.get(), "{letter}");
    }
}

#[test]
fn a_letter_held_with_shift_still_does_nothing() {
    for letter in ["P", "O", "E", "T"] {
        let bench = bench();
        let stroke = ("none", vec![Key::Control, Key::Shift], letter.into());
        assert!(heard_from(&bench, &stroke).is_empty(), "{letter}");
    }
}

#[test]
fn removing_twice_without_moving_the_pointer_deletes_what_is_marked_each_time() {
    let bench = bench();
    let (_, held, text) = removing(&bench.panel);
    let first = id_of(&bench, 0);
    bench.panel.set_hovered(2);
    for left in [4, 3] {
        let marked = id_of(&bench, bench.panel.get_marked());
        press(&bench.panel, &held, &text);
        written(&bench);
        tick(300);
        assert!(!alive(&bench, marked));
        assert_eq!(bench.panel.get_cards().row_count(), left);
    }
    assert!(alive(&bench, first), "the first card was never marked");
}

#[test]
fn a_key_on_a_marked_card_closes_the_one_that_was_open() {
    let named = ("name", vec![], Key::F2.into());
    let asked = bench();
    for (what, held, text) in [named, tagging(&asked.panel), removing(&asked.panel)] {
        let bench = bench();
        let shut = height_of(&bench, 3);
        if what == "remove" {
            let id = id_of(&bench, 3);
            let store = bench.app.state.borrow().store.clone();
            store.set_pinned(id, true, 12).expect("pinned");
        }
        bench.panel.invoke_unfold_at(0);
        tick(300);
        bench.panel.set_hovered(3);
        press(&bench.panel, &held, &text);
        tick(300);
        assert_eq!(bench.panel.get_current(), 3, "{what}");
        assert!(!bench.panel.get_opened(), "{what}");
        assert_eq!(height_of(&bench, 3), shut, "{what}");
        assert_eq!(bench.panel.get_sheet_anchor(), top_of(&bench, 3), "{what}");
    }
}

#[test]
fn a_key_that_acts_on_no_card_leaves_the_chosen_one() {
    let bench = bench();
    let (_, held, text) = removing(&bench.panel);
    let heard = listening(&bench.panel);
    bench.panel.set_hovered(3);
    press(&bench.panel, &[Key::Control, Key::Shift], &text);
    bench.panel.set_sheet_open(false);
    bench.panel.set_query("clip".into());
    press(&bench.panel, &held, &text);
    assert!(heard.borrow().is_empty());
    assert_eq!(bench.panel.get_current(), 0);
}

#[test]
fn a_pointer_over_the_widened_view_marks_no_other_card() {
    for stroke in strokes_here() {
        let bench = bench();
        bench.panel.invoke_unfold_at(1);
        bench.panel.invoke_unfold_at(1);
        assert!(bench.panel.get_expanded());
        bench.panel.set_hovered(3);
        let widened = id_of(&bench, 1);
        assert_eq!(heard_from(&bench, &stroke), [(stroke.0, widened)]);
        assert_eq!(bench.panel.get_current(), 1, "{stroke:?}");
    }
}

#[test]
fn a_pointer_left_over_from_a_longer_list_is_ignored() {
    for stroke in strokes_here() {
        let bench = bench();
        bench.panel.set_hovered(9);
        let first = id_of(&bench, 0);
        assert_eq!(heard_from(&bench, &stroke), [(stroke.0, first)]);
        assert_eq!(bench.panel.get_current(), 0, "{stroke:?}");
    }
}

#[test]
fn a_key_on_the_picture_grid_acts_on_the_marked_one() {
    let naming = ("name", vec![], Key::F2.into());
    let naming_too = ("name", vec![Key::Control], "e".into());
    for stroke in [naming, naming_too, tagging(&bench().panel)] {
        let bench = bench();
        bench.panel.set_layout("image".into());
        bench.panel.set_way("grid".into());
        bench.panel.set_hovered(3);
        let marked = id_of(&bench, 3);
        assert_eq!(heard_from(&bench, &stroke), [(stroke.0, marked)]);
        assert_eq!(bench.panel.get_current(), 3, "{stroke:?}");
    }
}

#[test]
fn enter_on_a_marked_card_pastes_it_and_closes_the_one_that_was_open() {
    let bench = bench();
    let pasted = Rc::new(Cell::new(-1));
    let told = pasted.clone();
    bench.panel.on_paste(move |id| told.set(i64::from(id)));
    let shut = height_of(&bench, 3);
    bench.panel.invoke_unfold_at(0);
    tick(300);
    bench.panel.set_hovered(3);
    press(&bench.panel, &[], &Key::Return.into());
    assert_eq!(pasted.get(), id_of(&bench, 3));
    assert!(!bench.panel.get_opened());
    assert_eq!(height_of(&bench, 3), shut);
}
