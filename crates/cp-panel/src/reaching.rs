use crate::here;
use crate::note::note;
use crate::opening::{Landing, Reached, answered, landing_of};
use cp_store::Store;

pub fn reach_for(store: &Store, id: i64) -> Reached {
    let Ok(Some(item)) = store.item(id) else {
        note(&format!("{id} could not be looked up to open it"));
        return Reached::Refused;
    };
    let content = here::content_of(&item, None);
    let seen = crate::copies::opened(is_private(store, id));
    if let Some(extension) = crate::opening::written_as(item.kind) {
        let Some(text) = content.text.as_deref().filter(|said| !said.is_empty()) else {
            note(&format!("{id} has no text to write out"));
            return Reached::Refused;
        };
        crate::copies::sweep(&crate::copies::root(), std::time::SystemTime::now());
        let Some(spilled) = crate::opening::spilled_text(&seen, text, extension) else {
            note(&format!("{id} could not be written out to be read"));
            return Reached::Refused;
        };
        return opened(spilled, false);
    }
    if let Some(said) = content.text.as_deref()
        && let Some(url) = crate::opening::a_link_worth_opening(said.lines().next().unwrap_or(""))
    {
        let url = url.to_owned();
        let asking = cp_core::reading::begin(move || here::open_link(&url));
        return match answered(asking.waited(crate::opening::PATIENCE)) {
            Reached::Refused => Reached::NoLink,
            other => other,
        };
    }
    let said_path = crate::opening::first_of(&content.paths)
        .map(str::to_owned)
        .or_else(|| {
            content
                .text
                .as_deref()
                .map(|said| said.lines().next().unwrap_or("").trim().to_owned())
                .filter(|said| crate::opening::looks_like_a_path(said))
        });
    let on_disk = said_path.is_some();
    let path = match said_path {
        Some(said) => std::path::PathBuf::from(said),
        None => {
            let Some(bytes) = content.image else {
                note(&format!("{id} has nothing a viewer could be given"));
                return Reached::Refused;
            };
            crate::copies::sweep(&crate::copies::root(), std::time::SystemTime::now());
            let Some(spilled) = crate::opening::spilled(&seen, bytes) else {
                note(&format!("{id} could not be written out to be seen"));
                return Reached::Refused;
            };
            spilled
        }
    };
    opened(path, on_disk)
}

pub fn is_private(store: &Store, id: i64) -> bool {
    store.is_private(id).unwrap_or_else(|why| {
        note(&format!(
            "whether {id} is private could not be looked up, so its copy goes as if it were: {why}"
        ));
        true
    })
}

pub fn opened(path: std::path::PathBuf, on_disk: bool) -> Reached {
    let asking = cp_core::reading::begin(move || {
        let opened = here::open_path(&path);
        landing_of(opened, on_disk, path.exists())
    });
    match asking.waited(crate::opening::PATIENCE) {
        cp_core::reading::Waited::Answered(Landing::Opened) => Reached::Opened,
        cp_core::reading::Waited::Answered(Landing::Gone) => Reached::Missing,
        cp_core::reading::Waited::Answered(Landing::Refused) => Reached::Refused,
        cp_core::reading::Waited::StillRunning => Reached::Working,
        cp_core::reading::Waited::Gone => Reached::Refused,
    }
}
