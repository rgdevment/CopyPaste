use crate::FormRow;
use crate::say::Language;
use crate::say::pick_in;

pub const EMPTY: &str = "empty";
pub const KEEP: &str = "keep";

pub fn title(language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    pick_in(
        language,
        "¿VACIAR EL HISTORIAL?",
        "EMPTY THE HISTORY?",
        "清空历史记录？",
        "清空歷史紀錄？",
    )
}

pub fn warning(language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    pick_in(
        language,
        "no se puede deshacer",
        "it cannot be undone",
        "此操作无法撤销",
        "此操作無法撤銷",
    )
}

pub fn asks(language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    pick_in(
        language,
        "vaciar el historial",
        "empty the history",
        "清空历史记录",
        "清空歷史紀錄",
    )
}

pub fn failed(language: impl Into<Language> + Copy) -> &'static str {
    let language = language.into();
    pick_in(
        language,
        "no se pudo vaciar el historial",
        "the history could not be emptied",
        "无法清空历史记录",
        "無法清空歷史紀錄",
    )
}

pub fn rows(language: impl Into<Language> + Copy, loose: i64, pinned: i64) -> Vec<FormRow> {
    let language = language.into();
    vec![
        FormRow {
            key: KEEP.into(),
            label: pick_in(language, "Cancelar", "Cancel", "取消", "取消").into(),
            preview: Default::default(),
        },
        FormRow {
            key: EMPTY.into(),
            label: pick_in(language, "Vaciar", "Empty", "清空", "清空").into(),
            preview: reach(language, loose, pinned).into(),
        },
    ]
}

pub fn reach(language: impl Into<Language> + Copy, loose: i64, pinned: i64) -> String {
    let language = language.into();
    match (language, pinned) {
        (Language::TraditionalChinese, 0) => format!("刪除 {loose} 條紀錄，沒有固定內容"),
        (Language::Chinese, 0) => format!("删除 {loose} 条记录，没有固定内容"),
        (Language::TraditionalChinese, _) => {
            format!("刪除 {loose} 條紀錄，保留 {pinned} 條固定內容")
        }
        (Language::Chinese, _) => format!("删除 {loose} 条记录，保留 {pinned} 条固定内容"),
        (Language::Spanish, 0) => format!("borra {loose}; no hay anclados"),
        (Language::Spanish, 1) => format!("borra {loose} y conserva 1 anclado"),
        (Language::Spanish, _) => format!("borra {loose} y conserva {pinned} anclados"),
        (Language::English, 0) => format!("deletes {loose}; nothing is pinned"),
        (Language::English, _) => format!("deletes {loose} and keeps {pinned} pinned"),
    }
}

pub fn done(language: impl Into<Language> + Copy, pinned: i64) -> String {
    let language = language.into();
    match (language, pinned) {
        (Language::TraditionalChinese, 0) => "歷史紀錄已清空".into(),
        (Language::Chinese, 0) => "历史记录已清空".into(),
        (Language::TraditionalChinese, _) => format!("歷史紀錄已清空 · 保留 {pinned} 條固定內容"),
        (Language::Chinese, _) => format!("历史记录已清空 · 保留 {pinned} 条固定内容"),
        (Language::Spanish, 0) => "historial vacío".into(),
        (Language::Spanish, 1) => "historial vacío · se queda 1 anclado".into(),
        (Language::Spanish, _) => format!("historial vacío · se quedan {pinned} anclados"),
        (Language::English, 0) => "history emptied".into(),
        (Language::English, 1) => "history emptied · 1 pinned item stays".into(),
        (Language::English, _) => format!("history emptied · {pinned} pinned items stay"),
    }
}

#[cfg(test)]
#[path = "emptying_test.rs"]
mod tests;
