const PENDING: &str = "PENDING_";

fn main() {
    for (what, said) in [
        ("tauri.conf.json", include_str!("tauri.conf.json")),
        ("updater-spare.pub", include_str!("updater-spare.pub")),
    ] {
        assert!(
            !said.contains(PENDING),
            "{what} still holds a placeholder where an updater public key goes"
        );
    }
    println!("cargo:rustc-env=COPANDA_SLINT={}", slint_version());
    println!("cargo:rustc-env=COPANDA_BUILD={}", build_id());
    println!("cargo:rerun-if-changed=../../Cargo.lock");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    for watched in git_heads() {
        println!("cargo:rerun-if-changed={watched}");
    }
    tauri_build::build();
}

fn slint_version() -> String {
    let lock = std::fs::read_to_string("../../Cargo.lock").unwrap_or_default();
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line == "name = \"slint\""
            && let Some(version) = lines
                .next()
                .and_then(|next| next.strip_prefix("version = \""))
                .and_then(|rest| rest.strip_suffix('"'))
        {
            return version.to_owned();
        }
    }
    "unknown".to_owned()
}

fn build_id() -> String {
    if let Ok(sha) = std::env::var("GITHUB_SHA")
        && sha.len() >= 10
    {
        return sha[..10].to_owned();
    }
    std::process::Command::new("git")
        .args(["rev-parse", "--short=10", "HEAD"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .filter(|sha| !sha.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn git_heads() -> Vec<String> {
    let said = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
            .filter(|it| !it.is_empty())
    };
    let mut heads: Vec<String> = said(&["rev-parse", "--git-path", "HEAD"])
        .into_iter()
        .collect();
    if let Some(branch) = said(&["symbolic-ref", "-q", "HEAD"])
        && let Some(at) = said(&["rev-parse", "--git-path", &branch])
    {
        heads.push(at);
    }
    heads
}
