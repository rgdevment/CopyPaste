use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const MANIFEST: &str = "release-manifest.json";
pub const LATEST: &str = "latest.json";
pub const CANDIDATE: &str = "candidate.json";
pub const SIGNATURE: &str = ".minisig2";

pub const OURS: [&str; 3] = [
    "https://www.copanda.app/update/",
    "https://rgment.dev/update/copanda/",
    "https://raw.githubusercontent.com/rgment-dev/CopyPaste/manifest/",
];
const APP: &str = "copanda";
pub const ANNOUNCED_AT_MOST: usize = 4;
pub const LONGEST: usize = 256;
pub const ROOM: usize = 64 * 1024;
const EACH: Duration = Duration::from_secs(10);
const CONNECT: Duration = Duration::from_secs(3);
const HOPS: usize = 3;

const PRIMARY: Option<&str> = option_env!("COPANDA_FEED_KEY");
const SPARE: Option<&str> = option_env!("COPANDA_FEED_SPARE");

pub fn keys() -> Vec<&'static str> {
    carried(PRIMARY, SPARE)
}

pub fn carried(primary: Option<&'static str>, spare: Option<&'static str>) -> Vec<&'static str> {
    [primary, spare]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .collect()
}

pub fn signed_as(said: &[u8], signature: &[u8], keys: &[&str], name: &str) -> bool {
    let Ok(signature) = std::str::from_utf8(signature) else {
        return false;
    };
    let Ok(signature) = minisign_verify::Signature::decode(signature) else {
        return false;
    };
    let verified = keys
        .iter()
        .filter_map(|key| minisign_verify::PublicKey::from_base64(key).ok())
        .any(|key| key.verify(said, &signature, false).is_ok());
    let file = format!("file:{name}");
    let words = || signature.trusted_comment().split_whitespace();
    verified && words().any(|word| word == file) && words().any(|word| word == APP)
}

pub fn base(said: &str) -> Option<String> {
    let said = said.trim();
    if said.is_empty() || said.len() > LONGEST || said.contains(['?', '#']) {
        return None;
    }
    let mut at = said.parse::<tauri::Url>().ok()?;
    let plain = at.scheme() == "https"
        && at.host_str().is_some_and(|host| !host.is_empty())
        && at.username().is_empty()
        && at.password().is_none()
        && at.port().is_none();
    if !plain {
        return None;
    }
    if !at.path().ends_with('/') {
        let path = format!("{}/", at.path());
        at.set_path(&path);
    }
    let base = at.to_string();
    (base.len() <= LONGEST).then_some(base)
}

pub fn announced(said: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for one in said.iter().filter_map(|one| base(one)) {
        if kept.len() == ANNOUNCED_AT_MOST {
            break;
        }
        if !kept.contains(&one) {
            kept.push(one);
        }
    }
    kept
}

pub fn sources(own: Option<&str>, announced: &[String], signed: bool) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let own = own.and_then(base).filter(|_| signed);
    let ours = OURS.iter().map(|one| (*one).to_owned());
    let theirs = announced.iter().filter(|_| signed).cloned();
    for one in own.into_iter().chain(ours).chain(theirs) {
        if !all.contains(&one) {
            all.push(one);
        }
    }
    all
}

pub fn dated(said: &str) -> Option<&str> {
    let bytes = said.as_bytes();
    let shape = bytes.len() == 20
        && bytes.iter().enumerate().all(|(at, one)| match at {
            4 | 7 => *one == b'-',
            10 => *one == b'T',
            13 | 16 => *one == b':',
            19 => *one == b'Z',
            _ => one.is_ascii_digit(),
        });
    shape.then_some(said)
}

pub fn fresh_enough(published: Option<&str>, floor: Option<&str>) -> bool {
    match (published.and_then(dated), floor.and_then(dated)) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some(said), Some(floor)) => said >= floor,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Heard {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feeds: Vec<String>,
}

#[derive(serde::Deserialize)]
struct Said {
    #[serde(default)]
    published: Option<String>,
    #[serde(default)]
    feeds: Option<Vec<String>>,
}

pub fn heard(manifest: &[u8], was: &Heard) -> Option<Heard> {
    let said: Said = serde_json::from_slice(manifest).ok()?;
    let published = said.published.as_deref().and_then(dated);
    if !fresh_enough(published, was.published.as_deref()) {
        return None;
    }
    Some(Heard {
        published: published
            .map(str::to_owned)
            .or_else(|| was.published.clone()),
        feeds: said
            .feeds
            .map_or_else(|| was.feeds.clone(), |feeds| announced(&feeds)),
    })
}

fn at() -> Option<PathBuf> {
    Some(crate::settings::folder()?.join("feed.json"))
}

pub fn read_heard(said: &str) -> Heard {
    serde_json::from_str::<Heard>(said)
        .map(|held| Heard {
            published: held.published.filter(|one| dated(one).is_some()),
            feeds: announced(&held.feeds),
        })
        .unwrap_or_default()
}

pub fn kept() -> Heard {
    at().and_then(|path| std::fs::read_to_string(path).ok())
        .map(|said| read_heard(&said))
        .unwrap_or_default()
}

fn keep(heard: &Heard) {
    let Some(path) = at() else {
        return;
    };
    if let Ok(said) = serde_json::to_string(heard) {
        let _ = crate::update::laid_down(&path, said.as_bytes());
    }
}

pub fn own() -> Option<String> {
    let path = cp_config::at(&crate::settings::folder()?);
    cp_config::read(&path).ok()?.update_source
}

#[derive(Debug, PartialEq, Eq)]
pub enum Read {
    Unanswered,
    Unbelieved,
    Other,
    Said(Vec<u8>),
}

impl Read {
    const fn rank(&self) -> u8 {
        match self {
            Self::Unanswered => 0,
            Self::Unbelieved => 1,
            Self::Other => 2,
            Self::Said(_) => 3,
        }
    }

    pub fn over(self, other: Self) -> Self {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
}

enum Fetched {
    Down,
    Refused,
    Got(Vec<u8>),
}

fn client() -> Option<reqwest::Client> {
    crate::update::provided();
    reqwest::Client::builder()
        .user_agent(concat!("copypaste/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(CONNECT)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() > HOPS {
                attempt.error("too many redirects")
            } else if attempt.url().scheme() != "https" {
                attempt.error("a redirect away from https")
            } else {
                attempt.follow()
            }
        }))
        .build()
        .ok()
}

async fn fetched(client: &reqwest::Client, url: &str, until: Instant) -> Fetched {
    let left = until.saturating_duration_since(Instant::now()).min(EACH);
    if left.is_zero() {
        return Fetched::Down;
    }
    let Ok(mut answer) = client
        .get(url)
        .header("Cache-Control", "no-cache")
        .timeout(left)
        .send()
        .await
    else {
        return Fetched::Down;
    };
    if !answer.status().is_success() {
        return Fetched::Down;
    }
    if answer
        .content_length()
        .is_some_and(|size| size > ROOM as u64)
    {
        return Fetched::Refused;
    }
    let mut held = Vec::new();
    loop {
        match answer.chunk().await {
            Ok(Some(chunk)) if held.len() + chunk.len() > ROOM => return Fetched::Refused,
            Ok(Some(chunk)) => held.extend_from_slice(&chunk),
            Ok(None) => return Fetched::Got(held),
            Err(_) => return Fetched::Down,
        }
    }
}

async fn from_one(
    client: &reqwest::Client,
    url: &str,
    name: &str,
    keys: &[&str],
    wanted: &(dyn Fn(&[u8]) -> bool + Sync),
    until: Instant,
) -> Read {
    let fresh = format!("?at={}", crate::update::now());
    let mut read = Read::Unanswered;
    for past in ["", fresh.as_str()] {
        let said = match fetched(client, &format!("{url}{past}"), until).await {
            Fetched::Got(said) => said,
            Fetched::Refused => return read.over(Read::Unbelieved),
            Fetched::Down => return read,
        };
        let believed = keys.is_empty()
            || match fetched(client, &format!("{url}{SIGNATURE}{past}"), until).await {
                Fetched::Got(signature) => signed_as(&said, &signature, keys, name),
                Fetched::Refused => false,
                Fetched::Down => return read,
            };
        read = match (believed, believed && wanted(&said)) {
            (true, true) => return Read::Said(said),
            (true, false) => read.over(Read::Other),
            (false, _) => read.over(Read::Unbelieved),
        };
    }
    read
}

pub async fn read(
    sources: &[String],
    name: &str,
    keys: &[&str],
    wanted: &(dyn Fn(&[u8]) -> bool + Sync),
    patience: Duration,
) -> Read {
    let (read, set_aside) = gathered(sources, name, keys, wanted, patience).await;
    for line in set_aside {
        crate::note::note(&line);
    }
    read
}

pub async fn gathered(
    sources: &[String],
    name: &str,
    keys: &[&str],
    wanted: &(dyn Fn(&[u8]) -> bool + Sync),
    patience: Duration,
) -> (Read, Vec<String>) {
    let until = Instant::now() + patience;
    let mut set_aside = Vec::new();
    let Some(client) = client() else {
        return (Read::Unanswered, set_aside);
    };
    let mut read = Read::Unanswered;
    for base in sources {
        if Instant::now() >= until {
            break;
        }
        let url = format!("{base}{name}");
        match from_one(&client, &url, name, keys, wanted, until).await {
            Read::Said(said) => return (Read::Said(said), set_aside),
            Read::Unanswered => {}
            other => {
                let source = if OURS.contains(&base.as_str()) {
                    base.as_str()
                } else {
                    "a source of your own or one the feed announced"
                };
                set_aside.push(format!("{name} from {source} was set aside: {other:?}"));
                read = read.over(other);
            }
        }
    }
    (read, set_aside)
}

fn chain() -> (Vec<String>, Vec<&'static str>) {
    let keys = keys();
    let sources = sources(own().as_deref(), &kept().feeds, !keys.is_empty());
    (sources, keys)
}

pub async fn manifest(patience: Duration) -> Result<String, String> {
    let (sources, keys) = chain();
    let was = kept();
    let wanted = |said: &[u8]| heard(said, &was).is_some();
    match read(&sources, MANIFEST, &keys, &wanted, patience).await {
        Read::Said(said) => {
            if !keys.is_empty()
                && let Some(now) = heard(&said, &kept())
            {
                keep(&now);
            }
            String::from_utf8(said).map_err(|_| crate::update::UNREADABLE.to_owned())
        }
        Read::Unanswered => {
            crate::note::note("the release manifest could not be read from any source");
            Err(crate::update::OFFLINE.to_owned())
        }
        Read::Unbelieved | Read::Other => Err(crate::update::UNREADABLE.to_owned()),
    }
}

pub fn offers(said: &[u8], want: &str) -> bool {
    serde_json::from_slice::<serde_json::Value>(said)
        .ok()
        .and_then(|one| one.get("version")?.as_str().map(str::to_owned))
        .is_some_and(|version| version == want)
}

pub async fn channel(
    want: &str,
    patience: Duration,
) -> Result<Option<serde_json::Value>, tauri_plugin_updater::Error> {
    let (sources, keys) = chain();
    let until = Instant::now() + patience;
    let wanted = |said: &[u8]| offers(said, want);
    let mut so_far = Read::Unanswered;
    for name in crate::update::feeds_for(want) {
        let left = until.saturating_duration_since(Instant::now());
        so_far = so_far.over(read(&sources, name, &keys, &wanted, left).await);
        if matches!(so_far, Read::Said(_)) {
            break;
        }
    }
    settled(so_far)
}

pub fn settled(read: Read) -> Result<Option<serde_json::Value>, tauri_plugin_updater::Error> {
    match read {
        Read::Said(said) => serde_json::from_slice(&said).map(Some).map_err(Into::into),
        Read::Other => Ok(None),
        Read::Unbelieved => Err(tauri_plugin_updater::Error::ReleaseNotFound),
        Read::Unanswered => Err(tauri_plugin_updater::Error::Network(
            "no source of the release feed answered".to_owned(),
        )),
    }
}

#[cfg(test)]
#[path = "feed_test.rs"]
mod tests;
