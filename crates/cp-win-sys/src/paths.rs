use std::path::{Path, PathBuf};

use cp_core::elsewhere::{HISTORY, Source, holds_ours};

pub const HOME: &str = ".copanda";

const OLD: &str = "CopyPaste";
const STORE_FAMILY: &str = "rgdevment.CopyPaste-ClipboardManager_kdjgfdc2rb3gc";
const STORE_PACKAGE: &str = "rgdevment.CopyPaste-ClipboardManager_";

pub const FROM_THE_FOLDER: &str = "local";
pub const FROM_THE_STORE: &str = "store";

fn profile() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .filter(|said| !said.is_empty())
        .map(PathBuf::from)
}

fn local() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .filter(|said| !said.is_empty())
        .map(PathBuf::from)
}

pub fn shared_home() -> Option<PathBuf> {
    Some(profile()?.join(HOME))
}

pub fn old_dir() -> Option<PathBuf> {
    Some(local()?.join(OLD))
}

pub fn usual_dir() -> Option<PathBuf> {
    let new = shared_home()?;
    if new.exists() {
        return Some(new);
    }
    let Some(old) = old_dir() else {
        return Some(new);
    };
    Some(usual_of(&new, &old, store_dir().as_deref()))
}

pub fn usual_of(new: &Path, old: &Path, store: Option<&Path>) -> PathBuf {
    if new.exists() {
        return new.to_path_buf();
    }
    let left = holds_ours(old) || store.is_some_and(holds_ours);
    match left {
        true => old.to_path_buf(),
        false => new.to_path_buf(),
    }
}

pub fn pointer_places() -> Vec<PathBuf> {
    match (usual_dir(), old_dir()) {
        (Some(usual), Some(old)) if usual == old => in_package(&old).into_iter().collect(),
        _ => Vec::new(),
    }
}

pub fn lives() -> Option<cp_core::elsewhere::Lives> {
    Some(cp_core::elsewhere::lives(usual_dir()?, &pointer_places()))
}

pub fn data_dir() -> Option<PathBuf> {
    cp_core::elsewhere::lived_in(usual_dir()?, &pointer_places())
}

pub fn database() -> Option<PathBuf> {
    Some(data_dir()?.join(HISTORY))
}

pub fn store_dir() -> Option<PathBuf> {
    store_dir_in(&local()?)
}

pub fn store_dir_in(local: &Path) -> Option<PathBuf> {
    let inside = |package: PathBuf| package.join("LocalCache").join("Local").join(OLD);
    let packages = local.join("Packages");
    let exact = inside(packages.join(STORE_FAMILY));
    if exact.is_dir() {
        return Some(exact);
    }
    std::fs::read_dir(&packages)
        .ok()?
        .filter_map(Result::ok)
        .filter(|one| one.file_name().to_string_lossy().starts_with(STORE_PACKAGE))
        .map(|one| inside(one.path()))
        .find(|at| at.is_dir())
}

pub fn runs_packaged() -> bool {
    std::env::current_exe().is_ok_and(|at| under_windows_apps(&at))
}

pub fn under_windows_apps(at: &Path) -> bool {
    at.components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("WindowsApps"))
}

pub fn old_sources() -> Vec<Source> {
    sources_of(old_dir(), store_dir(), runs_packaged())
}

pub fn sources_of(old: Option<PathBuf>, store: Option<PathBuf>, packaged: bool) -> Vec<Source> {
    let store_holds = store
        .as_deref()
        .is_some_and(cp_core::elsewhere::holds_history);
    if packaged {
        let Some(old) = old else {
            return Vec::new();
        };
        let (name, db) = match (store_holds, store) {
            (true, Some(store)) => (FROM_THE_STORE, store),
            _ => (FROM_THE_FOLDER, old.clone()),
        };
        return vec![Source {
            name,
            wal: vec![db.clone()],
            db,
            layers: vec![old],
        }];
    }
    let mut sources = Vec::new();
    if let Some(old) = &old {
        let wal = std::iter::once(old.clone())
            .chain(store.clone().filter(|_| !store_holds))
            .collect();
        let layers = std::iter::once(old.clone())
            .chain(store.clone().filter(|_| !store_holds))
            .collect();
        sources.push(Source {
            name: FROM_THE_FOLDER,
            db: old.clone(),
            wal,
            layers,
        });
    }
    if let Some(store) = store {
        sources.push(Source {
            name: FROM_THE_STORE,
            db: store.clone(),
            wal: vec![store.clone()],
            layers: [Some(store), old].into_iter().flatten().collect(),
        });
    }
    sources
}

pub fn old_dirs() -> Vec<PathBuf> {
    if runs_packaged() {
        return Vec::new();
    }
    old_dir().into_iter().chain(store_dir()).collect()
}

pub fn tuck(home: &Path) -> std::io::Result<()> {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 0x2;
    let walked = home.join(cp_core::elsewhere::TUCKED);
    if !walked.exists() {
        let mine = format!("*{}:(OI)(CI)F", account()?);
        ran(
            "icacls.exe",
            &[
                home.as_os_str(),
                "/grant:r".as_ref(),
                mine.as_ref(),
                "*S-1-5-18:(OI)(CI)F".as_ref(),
            ],
        )?;
        ran("icacls.exe", &[home.as_os_str(), "/inheritance:r".as_ref()])?;
        std::fs::write(&walked, b"")?;
    }
    if std::fs::metadata(home)?.file_attributes() & HIDDEN != 0 {
        return Ok(());
    }
    ran("attrib.exe", &["+h".as_ref(), home.as_os_str()])
}

fn account() -> std::io::Result<String> {
    let said = quiet("whoami.exe")?
        .args(["/user", "/fo", "csv", "/nh"])
        .stdout(std::process::Stdio::piped())
        .output()?;
    String::from_utf8_lossy(&said.stdout)
        .split(',')
        .map(|one| one.trim().trim_matches('"').to_owned())
        .find(|one| one.starts_with("S-1-") && one.len() > 4)
        .ok_or_else(|| std::io::Error::other("this account's SID could not be read"))
}

fn ran(tool: &str, args: &[&std::ffi::OsStr]) -> std::io::Result<()> {
    let done = quiet(tool)?.args(args).status()?;
    match done.success() {
        true => Ok(()),
        false => Err(std::io::Error::other(format!("{tool} ended with {done}"))),
    }
}

fn quiet(tool: &str) -> std::io::Result<std::process::Command> {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let system = std::env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("System32"))
        .filter(|at| at.is_dir())
        .ok_or_else(|| std::io::Error::other("System32 was not found"))?;
    let mut command = std::process::Command::new(system.join(tool));
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(NO_WINDOW);
    Ok(command)
}

pub fn legacy_dir() -> Option<PathBuf> {
    Some(legacy_in(&local()?))
}

pub fn legacy_in(local: &Path) -> PathBuf {
    let plain = local.join(OLD);
    if plain.join("clipboard.db").exists() {
        return plain;
    }
    let packaged = in_package_of(local, &plain).unwrap_or_else(|| plain.clone());
    if packaged.join("clipboard.db").exists() {
        return packaged;
    }
    plain
}

pub fn in_package(path: &Path) -> Option<PathBuf> {
    in_package_of(&local()?, path)
}

pub fn in_package_of(local: &Path, path: &Path) -> Option<PathBuf> {
    let rest = path.strip_prefix(local).ok()?;
    Some(
        local
            .join("Packages")
            .join(STORE_FAMILY)
            .join("LocalCache")
            .join("Local")
            .join(rest),
    )
}

pub fn legacy_database() -> Option<PathBuf> {
    Some(legacy_dir()?.join("clipboard.db"))
}

pub fn thumbs_dir() -> Option<PathBuf> {
    Some(data_dir()?.join("thumbs"))
}

pub fn blobs_dir() -> Option<PathBuf> {
    Some(data_dir()?.join("blobs"))
}

pub fn pastes_dir() -> PathBuf {
    std::env::temp_dir().join("CopyPaste")
}

#[cfg(test)]
#[path = "paths_test.rs"]
mod tests;
