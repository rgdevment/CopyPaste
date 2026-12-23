use crate::{Card, Words};
use cp_core::words::panel;

pub fn wire(words: &Words<'_>) {
    words.on_placed(|at, of| {
        crate::say::current()
            .fill(panel::PLACED, &[("at", &at), ("of", &of)])
            .into()
    });
}

pub fn dress(words: &Words<'_>) {
    words.set_previous(crate::say::say(panel::PREVIOUS).into());
    words.set_next(crate::say::say(panel::NEXT).into());
    wire(words);
}

pub fn of(card: &Card, token: &crate::token::Said) -> String {
    let private = !card.badge.is_empty() && card.badge != "JWT";
    let shown = cut(
        &shown_in(card, token),
        crate::face::WORDS_PER_LINE * usize::try_from(card.shut_lines).unwrap_or(1).max(1),
    );
    [
        card.name.as_str(),
        card.title.as_str(),
        &shown,
        card.alert.as_str(),
        if private {
            crate::say::say(panel::PRIVATE_MARK)
        } else {
            ""
        },
        if card.pinned {
            crate::say::say(panel::PINNED_STATE)
        } else {
            ""
        },
    ]
    .into_iter()
    .map(str::trim)
    .filter(|one| !one.is_empty())
    .collect::<Vec<_>>()
    .join(", ")
}

fn shown_in(card: &Card, token: &crate::token::Said) -> String {
    let joined = |parts: &[&str]| {
        parts
            .iter()
            .map(|one| one.trim())
            .filter(|one| !one.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match card.face.as_str() {
        _ if card.kind == "token" => joined(&[&token.who, &token.life]),
        "found" | "found-thumb" => format!("{}{}{}", card.lead, card.hit, card.tail),
        "thumb" => joined(&[&card.headline, &card.media_measures]),
        "file" => joined(&[&card.headline, &card.files_said]),
        "media" => joined(&[&card.headline, &card.media_clock, &card.media_measures]),
        "keys" => joined(&[&card.shape_said, &card.shape_keys]),
        "link" => format!("{}{}", card.link_domain, card.link_path),
        "block" if card.shut_lines > 1 => joined(&[&card.line_one, &card.line_two]),
        "block" => card.line_one.to_string(),
        _ => card.squeezed.to_string(),
    }
}

fn cut(said: &str, most: usize) -> String {
    match said.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", said[..end].trim_end()),
        None => said.to_owned(),
    }
}

#[cfg(test)]
#[path = "app_spoken_test.rs"]
mod tests;
