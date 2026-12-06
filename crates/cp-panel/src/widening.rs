pub fn widen(ui: &crate::Panel, store: &cp_store::Store, loaded: usize, index: i32) {
    use slint::Model;
    let Some(card) = usize::try_from(index)
        .ok()
        .and_then(|at| ui.get_cards().row_data(at))
    else {
        return;
    };
    let shown = match store.item(i64::from(card.id)) {
        Ok(Some(item)) => {
            let content = crate::here::content_of(&item, None);
            crate::big::shown_of(
                item.kind,
                content.text.as_deref(),
                &content.paths,
                content.image,
            )
        }
        Ok(None) => crate::big::Shown::default(),
        Err(why) => {
            crate::note::note(&format!("{} could not be read to widen it: {why}", card.id));
            crate::big::Shown::default()
        }
    };
    ui.set_big(crate::Big {
        id: card.id,
        text: shown.text.into(),
        mono: shown.mono,
        pictured: shown.pixels.is_some(),
        picture: shown
            .pixels
            .as_ref()
            .map(crate::big::image_of)
            .unwrap_or_default(),
        measures: shown.measures.into(),
        domain: shown.domain.into(),
        rest: Default::default(),
    });
    ui.set_at_said(
        crate::big::at_said(
            crate::say::current(),
            usize::try_from(index).unwrap_or(0),
            i64::from(ui.get_total()),
            loaded,
        )
        .into(),
    );
}

#[cfg(test)]
#[path = "widening_test.rs"]
mod tests;
