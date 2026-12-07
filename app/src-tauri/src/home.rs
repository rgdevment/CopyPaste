use cp_store::homing::Settled;

const NOTICE_AFTER: std::time::Duration = std::time::Duration::from_secs(1);

fn moving_said() -> String {
    let kept = crate::settings::settings().ok();
    crate::tray::language_for(kept.as_ref().and_then(|one| one.locale.as_deref()))
        .say(cp_core::words::tray::MOVING_DATA)
        .to_owned()
}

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
    let sources = cp_win_sys::paths::old_sources();
    let notice = cp_store::homing::moves(&new, &sources)
        .then(|| cp_win_sys::notice::Notice::after(NOTICE_AFTER, &moving_said()));
    let settled = cp_store::homing::settle(
        &new,
        &sources,
        &cp_win_sys::paths::old_dirs(),
        &std::env::temp_dir().join("cp-homing"),
        at,
        &crate::note::note,
    );
    if notice.is_some_and(cp_win_sys::notice::Notice::close) {
        crate::note::note("the move was long enough to be said on screen while it ran");
    }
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
