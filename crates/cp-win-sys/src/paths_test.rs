use super::*;

#[test]
fn everything_hangs_from_one_folder() {
    let root = data_dir().expect("LOCALAPPDATA");
    for path in [
        database().expect("base"),
        blobs_dir().expect("blobs"),
        thumbs_dir().expect("miniaturas"),
    ] {
        assert!(path.starts_with(&root), "{path:?} stepped outside {root:?}");
    }
}

#[test]
fn the_shared_home_is_in_the_profile_and_never_roaming() {
    let root = shared_home().expect("USERPROFILE");
    let text = root.to_string_lossy().to_ascii_lowercase();
    assert!(text.ends_with(HOME), "{text}");
    assert!(
        !text.contains("roaming"),
        "a roaming profile would upload the history to the network: {text}"
    );
}

#[test]
fn the_new_database_never_touches_the_one_from_2x() {
    assert_ne!(database(), legacy_database());
    assert_eq!(
        database().and_then(|p| p.file_name().map(std::ffi::OsString::from)),
        Some("history.db".into())
    );
    assert_eq!(
        legacy_database().and_then(|p| p.file_name().map(std::ffi::OsString::from)),
        Some("clipboard.db".into())
    );
}

#[test]
fn what_is_pasted_out_of_the_history_lands_in_temp_not_in_the_data_folder() {
    let pastes = pastes_dir();
    assert!(pastes.starts_with(std::env::temp_dir()), "{pastes:?}");
    if let Some(root) = data_dir() {
        assert!(!pastes.starts_with(&root), "{pastes:?} no es historial");
    }
    assert_eq!(
        pastes.file_name().and_then(|n| n.to_str()),
        Some("CopyPaste")
    );
}

#[test]
fn the_old_folder_is_the_one_2x_already_uses_and_stays_in_use_until_it_moves() {
    let local = scratch("two-x");
    let old = local.join("CopyPaste");
    std::fs::create_dir_all(&old).expect("old");
    std::fs::write(old.join("history.db"), b"kept").expect("history");
    assert_eq!(legacy_in(&local), old);
    assert_eq!(usual_of(&local.join(HOME), &old, None), old);
    assert_eq!(
        old_dir().and_then(|dir| dir.file_name().map(std::ffi::OsString::from)),
        Some("CopyPaste".into())
    );
    let _ = std::fs::remove_dir_all(&local);
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cp-legacy-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

fn packaged_in(local: &std::path::Path) -> PathBuf {
    local
        .join("Packages")
        .join(STORE_FAMILY)
        .join("LocalCache")
        .join("Local")
        .join("CopyPaste")
}

#[test]
fn the_2x_history_is_looked_for_where_the_installer_left_it_first() {
    let local = scratch("plain");
    std::fs::create_dir_all(local.join("CopyPaste")).expect("plain");
    std::fs::write(local.join("CopyPaste").join("clipboard.db"), b"x").expect("db");
    std::fs::create_dir_all(packaged_in(&local)).expect("packaged");
    std::fs::write(packaged_in(&local).join("clipboard.db"), b"x").expect("db");
    assert_eq!(legacy_in(&local), local.join("CopyPaste"));
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn a_2x_from_the_store_alone_is_found_inside_its_package() {
    let local = scratch("store");
    std::fs::create_dir_all(packaged_in(&local)).expect("packaged");
    std::fs::write(packaged_in(&local).join("clipboard.db"), b"x").expect("db");
    assert_eq!(legacy_in(&local), packaged_in(&local));
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn with_no_2x_anywhere_the_plain_folder_is_the_answer() {
    let local = scratch("none");
    assert_eq!(legacy_in(&local), local.join("CopyPaste"));
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn a_folder_under_local_app_data_has_its_twin_inside_the_package() {
    let local = std::path::Path::new(r"C:\Users\u\AppData\Local");
    assert_eq!(
        in_package_of(local, &local.join("CopyPaste").join("logs")),
        Some(packaged_in(local).join("logs"))
    );
    assert_eq!(
        in_package_of(local, std::path::Path::new(r"D:\elsewhere")),
        None
    );
}

#[test]
fn the_package_twin_is_looked_for_under_this_machine_s_local_app_data() {
    let Some(dir) = old_dir() else {
        return;
    };
    let local = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("local"));
    assert_eq!(in_package(&dir), in_package_of(&local, &dir));
    assert!(in_package(&dir).is_some_and(|it| it.ends_with("CopyPaste")));
}

fn holding(dir: &std::path::Path) {
    std::fs::create_dir_all(dir).expect("dir");
    std::fs::write(dir.join(HISTORY), b"x").expect("history");
}

#[test]
fn an_existing_shared_home_always_wins() {
    let local = scratch("usual-new");
    let (new, old) = (local.join(".copanda"), local.join("CopyPaste"));
    std::fs::create_dir_all(&new).expect("new");
    holding(&old);
    assert_eq!(usual_of(&new, &old, None), new);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn a_history_left_in_the_old_folder_keeps_it_as_the_usual_one_until_it_moves() {
    let local = scratch("usual-old");
    let (new, old) = (local.join(".copanda"), local.join("CopyPaste"));
    holding(&old);
    assert_eq!(usual_of(&new, &old, None), old);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn a_history_only_in_the_store_folder_also_points_at_the_old_folder() {
    let local = scratch("usual-store");
    let (new, old, store) = (
        local.join(".copanda"),
        local.join("CopyPaste"),
        local.join("store"),
    );
    holding(&store);
    assert_eq!(usual_of(&new, &old, Some(&store)), old);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn with_nothing_anywhere_or_only_empty_folders_the_shared_home_is_the_answer() {
    let local = scratch("usual-none");
    let (new, old, store) = (
        local.join(".copanda"),
        local.join("CopyPaste"),
        local.join("store"),
    );
    std::fs::create_dir_all(&old).expect("old");
    std::fs::create_dir_all(&store).expect("store");
    assert_eq!(usual_of(&new, &old, Some(&store)), new);
    assert_eq!(usual_of(&new, &old, None), new);
    let _ = std::fs::remove_dir_all(&local);
}

fn dirs(root: &std::path::Path) -> (PathBuf, PathBuf) {
    (root.join("CopyPaste"), root.join("store"))
}

#[test]
fn a_packaged_copy_without_a_store_history_reads_the_old_folder_for_everything() {
    let (old, store) = dirs(std::path::Path::new("base"));
    let sources = sources_of(Some(old.clone()), Some(store), true);
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].name, FROM_THE_FOLDER);
    assert_eq!(sources[0].db, old);
    assert_eq!(sources[0].wal, vec![old.clone()]);
    assert_eq!(sources[0].layers, vec![old]);
}

#[test]
fn a_packaged_copy_with_a_store_history_reads_it_laid_over_the_old_folder() {
    let local = scratch("src-packaged");
    let (old, store) = dirs(&local);
    holding(&store);
    let sources = sources_of(Some(old.clone()), Some(store.clone()), true);
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].name, FROM_THE_STORE);
    assert_eq!(sources[0].db, store);
    assert_eq!(sources[0].wal, vec![store]);
    assert_eq!(sources[0].layers, vec![old]);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn a_packaged_copy_with_no_old_folder_has_no_sources() {
    assert!(sources_of(None, Some(PathBuf::from("store")), true).is_empty());
}

#[test]
fn an_unpackaged_copy_without_a_store_history_lets_the_old_one_use_the_store_wal() {
    let local = scratch("src-plain");
    let (old, store) = dirs(&local);
    std::fs::create_dir_all(&store).expect("store");
    let sources = sources_of(Some(old.clone()), Some(store.clone()), false);
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].name, FROM_THE_FOLDER);
    assert_eq!(sources[0].db, old);
    assert_eq!(sources[0].wal, vec![old.clone(), store.clone()]);
    assert_eq!(sources[0].layers, vec![old.clone(), store.clone()]);
    assert_eq!(sources[1].name, FROM_THE_STORE);
    assert_eq!(sources[1].db, store);
    assert_eq!(sources[1].wal, vec![store.clone()]);
    assert_eq!(sources[1].layers, vec![store, old]);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn an_unpackaged_copy_with_a_store_history_keeps_the_two_histories_apart() {
    let local = scratch("src-both");
    let (old, store) = dirs(&local);
    holding(&store);
    let sources = sources_of(Some(old.clone()), Some(store.clone()), false);
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].wal, vec![old.clone()]);
    assert_eq!(sources[1].db, store);
    assert_eq!(sources[1].layers, vec![store, old]);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn an_unpackaged_copy_sees_only_what_exists() {
    let (old, store) = dirs(std::path::Path::new("base"));
    assert!(sources_of(None, None, false).is_empty());
    let only_old = sources_of(Some(old), None, false);
    assert_eq!(only_old.len(), 1);
    assert_eq!(only_old[0].name, FROM_THE_FOLDER);
    let only_store = sources_of(None, Some(store), false);
    assert_eq!(only_store.len(), 1);
    assert_eq!(only_store[0].name, FROM_THE_STORE);
    assert_eq!(only_store[0].layers.len(), 1);
}

fn inside_package(local: &std::path::Path, package: &str) -> PathBuf {
    let at = local
        .join("Packages")
        .join(package)
        .join("LocalCache")
        .join("Local")
        .join("CopyPaste");
    std::fs::create_dir_all(&at).expect("package");
    at
}

#[test]
fn the_store_folder_is_the_exact_family_when_it_exists() {
    let local = scratch("store-exact");
    let exact = inside_package(&local, STORE_FAMILY);
    inside_package(&local, "rgdevment.CopyPaste-ClipboardManager_other");
    assert_eq!(store_dir_in(&local), Some(exact));
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn the_store_folder_falls_back_to_the_same_package_under_another_family_suffix() {
    let local = scratch("store-suffix");
    let found = inside_package(&local, "rgdevment.CopyPaste-ClipboardManager_otherhash");
    assert_eq!(store_dir_in(&local), Some(found));
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn another_publishers_package_or_a_prefix_lookalike_is_never_the_store_folder() {
    let local = scratch("store-other");
    inside_package(
        &local,
        "someoneelse.CopyPaste-ClipboardManager_kdjgfdc2rb3gc",
    );
    inside_package(&local, "rgdevment.CopyPaste-ClipboardManager-Dev_abc");
    inside_package(&local, "rgdevment.CopyPaste-ClipboardManagerX_abc");
    assert_eq!(store_dir_in(&local), None);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn the_store_folder_is_absent_without_packages_or_without_the_data_folder_inside() {
    let local = scratch("store-none");
    assert_eq!(store_dir_in(&local), None);
    std::fs::create_dir_all(local.join("Packages").join(STORE_FAMILY)).expect("package");
    assert_eq!(store_dir_in(&local), None);
    let _ = std::fs::remove_dir_all(&local);
}

#[test]
fn only_a_windows_apps_folder_counts_as_packaged_whatever_its_case() {
    for yes in [
        r"C:\Program Files\WindowsApps\rgdevment.CopyPaste_3.0_x64__kdj\copanda.exe",
        r"C:\Program Files\windowsapps\x\copanda.exe",
    ] {
        assert!(under_windows_apps(std::path::Path::new(yes)), "{yes}");
    }
    for no in [
        r"C:\Program Files\CoPanda\copanda.exe",
        r"C:\Users\u\AppData\Local\Programs\WindowsAppsX\copanda.exe",
        r"C:\Users\u\Apps\copanda.exe",
    ] {
        assert!(!under_windows_apps(std::path::Path::new(no)), "{no}");
    }
}
