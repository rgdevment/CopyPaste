use crate::FormRow;
use crate::say::pick_in;

pub const EMPTY: &str = "empty";
pub const KEEP: &str = "keep";

pub fn title(english: bool) -> &'static str {
    pick_in(english, "¿VACIAR EL HISTORIAL?", "EMPTY THE HISTORY?")
}

pub fn warning(english: bool) -> &'static str {
    pick_in(english, "no se puede deshacer", "it cannot be undone")
}

pub fn asks(english: bool) -> &'static str {
    pick_in(english, "vaciar el historial", "empty the history")
}

pub fn failed(english: bool) -> &'static str {
    pick_in(
        english,
        "no se pudo vaciar el historial",
        "the history could not be emptied",
    )
}

pub fn rows(english: bool, loose: i64, pinned: i64) -> Vec<FormRow> {
    vec![
        FormRow {
            key: KEEP.into(),
            label: pick_in(english, "Cancelar", "Cancel").into(),
            preview: Default::default(),
        },
        FormRow {
            key: EMPTY.into(),
            label: pick_in(english, "Vaciar", "Empty").into(),
            preview: reach(english, loose, pinned).into(),
        },
    ]
}

pub fn reach(english: bool, loose: i64, pinned: i64) -> String {
    match (english, pinned) {
        (false, 0) => format!("borra {loose}; no hay anclados"),
        (false, 1) => format!("borra {loose} y conserva 1 anclado"),
        (false, _) => format!("borra {loose} y conserva {pinned} anclados"),
        (true, 0) => format!("deletes {loose}; nothing is pinned"),
        (true, _) => format!("deletes {loose} and keeps {pinned} pinned"),
    }
}

pub fn done(english: bool, pinned: i64) -> String {
    match (english, pinned) {
        (false, 0) => "historial vacío".into(),
        (false, 1) => "historial vacío · se queda 1 anclado".into(),
        (false, _) => format!("historial vacío · se quedan {pinned} anclados"),
        (true, 0) => "history emptied".into(),
        (true, 1) => "history emptied · 1 pinned item stays".into(),
        (true, _) => format!("history emptied · {pinned} pinned items stay"),
    }
}

#[cfg(test)]
#[path = "emptying_test.rs"]
mod tests;
