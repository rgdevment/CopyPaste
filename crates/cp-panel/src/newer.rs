use crate::say::Language;
use std::path::Path;

pub const FOUND: &str = "update.json";
pub const PUT_AWAY: &str = "update-put-away";

pub fn waiting(found: &str, here: &str, put_away: Option<&str>) -> Option<String> {
    let said: serde_json::Value = serde_json::from_str(found).ok()?;
    if said.get("from")?.as_str()? != here {
        return None;
    }
    let version = said.get("found")?.as_str()?.trim();
    let away = put_away.map(str::trim);
    (!version.is_empty() && version != here && away != Some(version)).then(|| version.to_owned())
}

pub fn waiting_in(dir: &Path, here: &str) -> Option<String> {
    let found = std::fs::read_to_string(dir.join(FOUND)).ok()?;
    let away = std::fs::read_to_string(dir.join(PUT_AWAY)).ok();
    waiting(&found, here, away.as_deref())
}

pub fn put_away_in(dir: &Path, version: &str) -> std::io::Result<()> {
    std::fs::write(dir.join(PUT_AWAY), version)
}

pub fn line_of(version: &str, language: Language) -> String {
    language.fill(
        cp_core::words::panel::UPDATE_READY,
        &[("version", &version)],
    )
}

pub fn show_strips(ui: &crate::Panel, private: bool) {
    ui.set_private_line(private_line(private).into());
    ui.set_update_line(newer_line().into());
}

pub fn private_line(private: bool) -> &'static str {
    if private {
        crate::say::say(cp_core::words::panel::PRIVATE_ON)
    } else {
        ""
    }
}

fn newer_line() -> String {
    crate::here::data_dir()
        .and_then(|dir| waiting_in(&dir, env!("CARGO_PKG_VERSION")))
        .map(|version| line_of(&version, crate::say::current()))
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "newer_test.rs"]
mod tests;
