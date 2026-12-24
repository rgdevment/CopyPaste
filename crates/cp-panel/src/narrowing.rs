use crate::here;
use crate::note::note;
use crate::writer::Settled;
use cp_core::kind::Kind;
use cp_store::Store;
use cp_store::regroup::Narrowed;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unwanted {
    pub id: i64,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub files: i64,
    pub preview: String,
    pub first_gone: bool,
    pub kind: Option<Kind>,
}

pub fn taken_out(store: &Store, unwanted: &Unwanted, at: i64) -> cp_store::Result<Settled> {
    let id = unwanted.id;
    let Some(item) = store.item(id)? else {
        return Ok(Settled::Gone);
    };
    let mut left = here::content_of(&item, None).paths;
    let Some(place) = left.iter().position(|path| *path == unwanted.path) else {
        return Ok(Settled::Left(Left {
            files: count_of(&left),
            preview: crate::engine::preview_of(&item),
            first_gone: false,
            kind: item.kind,
        }));
    };
    if left.len() < 2 {
        note(&format!("the only file left in {id} was not taken out"));
        return Ok(Settled::Failed);
    }
    left.remove(place);
    let mut narrowed = here::narrowed(&item, &left);
    let first_gone = place == 0;
    if first_gone {
        narrowed.kind = Some(here::kind_of_files(&narrowed));
    }
    let preview = crate::engine::preview_of(&narrowed);
    let jobs = if first_gone {
        crate::engine::jobs_for(&narrowed)
    } else {
        &[]
    };
    let files = count_of(&left);
    store.narrow_files(
        id,
        &Narrowed {
            item: &narrowed,
            preview: &preview,
            files,
            first_gone,
            jobs,
        },
        at,
    )?;
    Ok(Settled::Left(Left {
        files,
        preview,
        first_gone,
        kind: narrowed.kind,
    }))
}

fn count_of(paths: &[String]) -> i64 {
    i64::try_from(paths.len()).unwrap_or(i64::MAX)
}

#[cfg(test)]
#[path = "narrowing_test.rs"]
mod tests;
