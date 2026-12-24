use crate::{Panel, Words};
use i_slint_core::input::{InternalKeyEvent, KeyEventType};
use i_slint_core::item_tree::ItemRc;
use i_slint_core::items::{ComplexText, SimpleText};
use i_slint_core::window::WindowInner;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

const HINT: &str = "a hint";

fn shown(set: impl FnOnce(&Panel)) -> Panel {
    i_slint_backend_testing::init_no_event_loop();
    let panel = Panel::new().expect("the panel builds");
    panel
        .window()
        .set_size(slint::LogicalSize::new(480.0, 620.0));
    set(&panel);
    panel.show().expect("the panel shows");
    panel
}

fn composes(panel: &Panel, kind: KeyEventType, preedit: &str, text: &str) {
    let mut event = InternalKeyEvent {
        event_type: kind,
        preedit_text: preedit.into(),
        ..Default::default()
    };
    event.key_event.text = text.into();
    panel.window().dispatch_event(WindowEvent::internal(event));
}

pub fn shows(item: &ItemRc, wanted: &str) -> bool {
    if !item.is_visible() {
        return false;
    }
    let said = item
        .downcast::<SimpleText>()
        .map(|one| one.as_pin_ref().text())
        .or_else(|| {
            item.downcast::<ComplexText>()
                .map(|one| one.as_pin_ref().text())
        });
    if said.is_some_and(|said| said == wanted) {
        return true;
    }
    let mut child = item.first_child();
    while let Some(one) = child {
        if shows(&one, wanted) {
            return true;
        }
        child = one.next_sibling();
    }
    false
}

fn hinted(panel: &Panel) -> bool {
    let root = ItemRc::new_root(WindowInner::from_pub(panel.window()).component());
    shows(&root, HINT)
}

fn hides_while_composing(panel: &Panel) {
    assert!(hinted(panel), "an empty field shows its hint");
    composes(panel, KeyEventType::UpdateComposition, "にほん", "");
    assert!(!hinted(panel), "the hint is painted under the text");
    composes(panel, KeyEventType::UpdateComposition, "", "");
    assert!(hinted(panel), "the hint is back once it is empty");
    composes(panel, KeyEventType::CommitComposition, "", "日本");
    assert!(!hinted(panel), "the hint stays with text written");
}

#[test]
fn the_hint_of_the_search_hides_while_a_word_is_composed() {
    let panel = shown(|panel| panel.global::<Words>().set_hint(HINT.into()));
    panel.invoke_focus_search();
    hides_while_composing(&panel);
    assert_eq!(panel.get_query(), "日本");
}

#[test]
fn the_hint_of_the_tags_hides_while_a_word_is_composed() {
    let panel = shown(|panel| {
        panel.global::<Words>().set_tags_hint(HINT.into());
        panel.set_tags_open(true);
    });
    hides_while_composing(&panel);
}
