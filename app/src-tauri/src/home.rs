use cp_store::homing::Settled;

pub fn settle() {
    let Some(new) = cp_win_sys::paths::shared_home() else {
        crate::note::note("the profile folder was not found, so the data stays where it was");
        return;
    };
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        });
    let settled = cp_store::homing::settle(
        &new,
        &cp_win_sys::paths::old_sources(),
        &cp_win_sys::paths::old_dirs(),
        at,
        &crate::note::note,
    );
    match &settled {
        Settled::Moved => crate::note::note(&format!("the data moved to {}", new.display())),
        Settled::Failed(why) => crate::note::note(&format!(
            "the data stays where it was this time, it did not move to {}: {why}",
            new.display()
        )),
        Settled::Fresh | Settled::AlreadyThere => {}
    }
    if matches!(settled, Settled::Failed(_)) {
        return;
    }
    if let Err(why) = std::fs::create_dir_all(&new) {
        crate::note::note(&format!("{} could not be made: {why}", new.display()));
        return;
    }
    if let Err(why) = cp_win_sys::paths::tuck(&new) {
        crate::note::note(&format!(
            "{} could not be hidden and kept to this account yet, the next start tries again: {why}",
            new.display()
        ));
    }
}

pub fn refence() {
    if let Some(new) = cp_win_sys::paths::shared_home().filter(|new| new.exists()) {
        cp_store::homing::fence_all(&new, &cp_win_sys::paths::old_dirs(), &crate::note::note);
    }
}
