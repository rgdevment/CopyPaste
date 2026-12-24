use cp_core::keeping::Lasts;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub mod look;
pub mod palette;
pub mod rules;
pub mod tag_rules;

pub use look::{Accent, BubbleColor, BubbleShape, BubbleSize, Density, PanelSize, TextSize};

pub const FILE: &str = "config.toml";

pub const SHORTCUT: &str = "Ctrl+Alt+V";

#[cfg(target_os = "macos")]
pub const PLAIN_SHORTCUT: &str = "Ctrl+Shift+V";
#[cfg(not(target_os = "macos"))]
pub const PLAIN_SHORTCUT: &str = "Alt+Shift+V";

pub const FORMS_SHORTCUT: &str = "Ctrl+Alt+P";

pub const REVISED: u32 = 2;
const BUBBLE_BY_DEFAULT: bool = !cfg!(target_os = "macos");

#[cfg(target_os = "macos")]
const FORMER_SHORTCUT: &str = "Cmd+Alt+V";

#[cfg(target_os = "macos")]
pub const THE_SYSTEMS: &[&str] = &[
    "Ctrl+C",
    "Ctrl+X",
    "Ctrl+V",
    "Ctrl+Insert",
    "Shift+Insert",
    "Shift+Delete",
    "Cmd+C",
    "Cmd+X",
    "Cmd+V",
];
#[cfg(not(target_os = "macos"))]
pub const THE_SYSTEMS: &[&str] = &[
    "Ctrl+C",
    "Ctrl+X",
    "Ctrl+V",
    "Ctrl+Insert",
    "Shift+Insert",
    "Shift+Delete",
];

const HOURS_A_DAY: u32 = 24;
pub const KEEPS_DAYS: u16 = 30;

pub const IMAGES_QUOTA_MB: u32 = 5120;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the file: {0}")]
    File(#[from] std::io::Error),
    #[error("the settings are not valid TOML: {0}")]
    Malformed(#[from] toml::de::Error),
    #[error("the settings could not be written: {0}")]
    Unwritable(#[from] toml::ser::Error),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PasteWith {
    DoubleClick,
    #[default]
    SingleClick,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OpensAt {
    #[default]
    Newest,
    WhereLeft,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThumbQuality {
    Low,
    #[default]
    Medium,
    High,
}

impl ThumbQuality {
    #[must_use]
    pub const fn side(self) -> u32 {
        match self {
            Self::Low => 160,
            Self::Medium => 256,
            Self::High => 768,
        }
    }

    #[must_use]
    pub const fn held_bytes(self) -> usize {
        match self {
            Self::Low => 8 * 1024 * 1024,
            Self::Medium => 16 * 1024 * 1024,
            Self::High => 96 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PrivateFor {
    UntilClosed,
    TwelveHours,
    SevenDays,
    LikeHistory,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChipsOrder {
    #[default]
    ByUse,
    ByHand,
}

pub const PRIVATE_AT_MOST_MS: i64 = 12 * 60 * 60 * 1_000;

const A_WEEK_MS: i64 = 7 * 24 * 60 * 60 * 1_000;

impl PrivateFor {
    #[must_use]
    pub const fn lasts_ms(self) -> Option<i64> {
        match self {
            PrivateFor::UntilClosed | PrivateFor::TwelveHours => Some(PRIVATE_AT_MOST_MS),
            PrivateFor::SevenDays => Some(A_WEEK_MS),
            PrivateFor::LikeHistory => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    pub locale: Option<String>,
    pub theme: Theme,
    pub shortcut: String,
    pub plain_shortcut: String,
    pub forms_shortcut: String,
    pub hides_when_left: bool,
    #[serde(with = "look::lenient")]
    pub paste_with: PasteWith,
    #[serde(with = "look::lenient")]
    pub opens_at: OpensAt,
    #[serde(with = "count")]
    pub keeps_days: Option<u16>,
    #[serde(
        deserialize_with = "maybe_said",
        skip_serializing_if = "Option::is_none"
    )]
    pub keeps: Option<String>,
    #[serde(with = "count", default)]
    pub images_quota_mb: Option<u32>,
    #[serde(with = "look::lenient")]
    pub thumb_quality: ThumbQuality,
    pub welcomed: Option<String>,
    #[serde(with = "look::lenient")]
    pub text_size: TextSize,
    #[serde(with = "look::lenient")]
    pub density: Density,
    pub font: Option<String>,
    pub code_font: Option<String>,
    #[serde(with = "look::lenient")]
    pub accent: Accent,
    #[serde(with = "look::lenient")]
    pub panel_size: PanelSize,
    pub high_contrast: bool,
    pub bubble: bool,
    #[serde(with = "look::lenient")]
    pub bubble_color: BubbleColor,
    #[serde(with = "look::lenient")]
    pub bubble_shape: BubbleShape,
    #[serde(with = "look::lenient")]
    pub bubble_size: BubbleSize,
    pub updates_itself: Option<bool>,
    pub updates_itself_put_off: Option<String>,
    pub candidates: Option<bool>,
    pub looks_for_updates: Option<bool>,
    pub update_source: Option<String>,
    pub keeps_private_windows: bool,
    pub keeps_screenshots: bool,
    #[serde(with = "maybe", skip_serializing_if = "Option::is_none")]
    pub private_for: Option<PrivateFor>,
    #[serde(with = "look::lenient")]
    pub chips_order: ChipsOrder,
    pub chips: Vec<String>,
    pub hidden_chips: Vec<String>,
    pub own_tags: Vec<String>,
    pub rules: Vec<rules::KeepRule>,
    #[serde(deserialize_with = "tag_rules::deserialize")]
    pub tag_rules: Vec<tag_rules::TagRule>,
    #[serde(default)]
    pub revised: u32,
    #[serde(
        with = "look::forgiving",
        skip_serializing_if = "look::Colors::is_plain"
    )]
    pub colors: look::Colors,
}

fn maybe_said<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Said {
        Word(String),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Said::deserialize(reader)? {
        Said::Word(said) => Some(said),
        Said::Other(_) => None,
    })
}

mod maybe {
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, StrDeserializer};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(
        value: &Option<super::PrivateFor>,
        writer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(writer)
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Said {
        Word(String),
        Other(serde::de::IgnoredAny),
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        reader: D,
    ) -> Result<Option<super::PrivateFor>, D::Error> {
        let Said::Word(said) = Said::deserialize(reader)? else {
            return Ok(None);
        };
        let plain: StrDeserializer<'_, Error> = said.as_str().into_deserializer();
        Ok(super::PrivateFor::deserialize(plain).ok())
    }
}

mod count {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S, T>(value: &Option<T>, writer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        T: Serialize + Default,
    {
        match value {
            Some(one) => one.serialize(writer),
            None => T::default().serialize(writer),
        }
    }

    pub fn deserialize<'de, D, T>(reader: D) -> Result<Option<T>, D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de> + Default + PartialEq,
    {
        let one = Option::<T>::deserialize(reader)?.unwrap_or_default();
        Ok((one != T::default()).then_some(one))
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            locale: None,
            theme: Theme::default(),
            shortcut: SHORTCUT.to_owned(),
            plain_shortcut: PLAIN_SHORTCUT.to_owned(),
            forms_shortcut: FORMS_SHORTCUT.to_owned(),
            hides_when_left: true,
            paste_with: PasteWith::default(),
            opens_at: OpensAt::default(),
            keeps_days: Some(KEEPS_DAYS),
            keeps: None,
            images_quota_mb: Some(IMAGES_QUOTA_MB),
            thumb_quality: ThumbQuality::default(),
            welcomed: None,
            text_size: TextSize::default(),
            density: Density::default(),
            font: None,
            code_font: None,
            accent: Accent::default(),
            panel_size: PanelSize::default(),
            high_contrast: false,
            bubble: BUBBLE_BY_DEFAULT,
            bubble_color: BubbleColor::default(),
            bubble_shape: BubbleShape::default(),
            bubble_size: BubbleSize::default(),
            updates_itself: None,
            updates_itself_put_off: None,
            candidates: None,
            looks_for_updates: None,
            update_source: None,
            keeps_private_windows: false,
            keeps_screenshots: false,
            private_for: None,
            chips_order: ChipsOrder::default(),
            chips: Vec::new(),
            hidden_chips: Vec::new(),
            own_tags: Vec::new(),
            rules: Vec::new(),
            tag_rules: Vec::new(),
            revised: REVISED,
            colors: look::Colors::default(),
        }
    }
}

impl Config {
    #[must_use]
    pub fn revised(self) -> Self {
        self.revised_where(BUBBLE_BY_DEFAULT)
    }

    #[must_use]
    fn revised_where(mut self, bubble_by_default: bool) -> Self {
        if self.revised < 1 {
            self.paste_with = PasteWith::SingleClick;
        }
        if self.revised < 2 && !bubble_by_default {
            self.bubble = false;
        }
        self.revised = self.revised.max(REVISED);
        self
    }

    #[must_use]
    pub fn private_span(&self) -> PrivateFor {
        self.private_for.unwrap_or(PrivateFor::TwelveHours)
    }

    #[must_use]
    pub fn private_turned_on(mut self, was: Option<&Config>) -> Self {
        let was_on = was.is_some_and(|one| one.keeps_private_windows);
        if self.keeps_private_windows && !was_on && self.private_for.is_none() {
            self.private_for = Some(PrivateFor::UntilClosed);
        }
        self
    }

    #[must_use]
    pub fn sane(mut self) -> Self {
        if self.shortcut.trim().is_empty() || the_systems(&self.shortcut) {
            self.shortcut = SHORTCUT.to_owned();
        }
        self.shortcut = self.shortcut.trim().to_owned();
        #[cfg(target_os = "macos")]
        if self.shortcut == FORMER_SHORTCUT {
            self.shortcut = SHORTCUT.to_owned();
        }
        self.plain_shortcut = self.plain_shortcut.trim().to_owned();
        self.forms_shortcut = self.forms_shortcut.trim().to_owned();
        if the_systems(&self.plain_shortcut) || same_keys(&self.plain_shortcut, &self.shortcut) {
            self.plain_shortcut.clear();
        }
        if the_systems(&self.forms_shortcut)
            || same_keys(&self.forms_shortcut, &self.shortcut)
            || same_keys(&self.forms_shortcut, &self.plain_shortcut)
        {
            self.forms_shortcut.clear();
        }
        let lasts = self.lasts();
        self = self.lasting(lasts);
        if self.images_quota_mb == Some(0) {
            self.images_quota_mb = None;
        }
        self.locale = trimmed(self.locale.take());
        self.welcomed = trimmed(self.welcomed.take());
        self.font = trimmed(self.font.take());
        self.code_font = trimmed(self.code_font.take());
        self.updates_itself_put_off = trimmed(self.updates_itself_put_off.take());
        self.rules = rules::tidied(std::mem::take(&mut self.rules));
        self.tag_rules = tag_rules::tidied(std::mem::take(&mut self.tag_rules));
        tag_rules::listed(&self.tag_rules, &mut self.own_tags);
        self
    }

    #[must_use]
    pub fn lasts(&self) -> Lasts {
        let days = self.keeps_days.filter(|days| *days > 0);
        self.keeps
            .as_deref()
            .and_then(Lasts::read)
            .filter(|lasts| in_days(*lasts) == Some(days))
            .unwrap_or_else(|| {
                days.map_or(Lasts::Forever, |days| {
                    Lasts::Hours(u32::from(days) * HOURS_A_DAY)
                })
            })
    }

    #[must_use]
    pub fn lasting(mut self, lasts: Lasts) -> Self {
        if let Some(days) = in_days(lasts) {
            let whole = match lasts {
                Lasts::Hours(hours) => hours % HOURS_A_DAY == 0,
                _ => lasts == Lasts::Forever,
            };
            self.keeps_days = days;
            self.keeps = (!whole).then(|| lasts.said());
        }
        self
    }

    #[must_use]
    pub fn goes_at_a_restart(&self) -> bool {
        self.lasts() == Lasts::Restart
            || self
                .keep_rules()
                .iter()
                .any(|rule| rule.lasts == Lasts::Restart)
    }

    #[must_use]
    pub fn keep_rules(&self) -> Vec<cp_core::keeping::Rule> {
        self.rules
            .iter()
            .filter_map(rules::KeepRule::understood)
            .collect()
    }
}

// an older version reads only the days, so they never let go of anything sooner than the real time does
fn in_days(lasts: Lasts) -> Option<Option<u16>> {
    match lasts {
        Lasts::Restart | Lasts::Forever => Some(None),
        Lasts::Hours(hours) => u16::try_from(hours.div_ceil(HOURS_A_DAY)).ok().map(Some),
        Lasts::Skip | Lasts::History => None,
    }
}

#[must_use]
pub fn same_keys(one: &str, other: &str) -> bool {
    let keys = |said: &str| {
        let mut keys: Vec<String> = said
            .split('+')
            .map(|key| canonical(&key.trim().to_lowercase()))
            .filter(|key| !key.is_empty())
            .collect();
        keys.sort_unstable();
        keys
    };
    let mine = keys(one);
    !mine.is_empty() && mine == keys(other)
}

fn canonical(key: &str) -> String {
    let key = key
        .strip_prefix("key")
        .filter(|rest| rest.len() == 1)
        .unwrap_or(key);
    let key = key
        .strip_prefix("digit")
        .filter(|rest| rest.len() == 1)
        .unwrap_or(key);
    match key {
        "control" => "ctrl",
        "option" => "alt",
        "command" | "super" | "meta" | "cmd" => "cmd",
        "cmdorctrl" | "commandorcontrol" | "cmdorcontrol" | "commandorctrl" => {
            if cfg!(target_os = "macos") {
                "cmd"
            } else {
                "ctrl"
            }
        }
        other => other,
    }
    .to_owned()
}

#[must_use]
pub fn the_systems(said: &str) -> bool {
    THE_SYSTEMS.iter().any(|one| same_keys(one, said))
}

fn trimmed(said: Option<String>) -> Option<String> {
    said.map(|one| one.trim().to_owned())
        .filter(|one| !one.is_empty())
}

#[must_use]
pub fn unlimited_for_the_former(config: &Config) -> Option<Config> {
    (config.images_quota_mb == Some(IMAGES_QUOTA_MB)).then(|| Config {
        images_quota_mb: None,
        ..config.clone()
    })
}

pub fn lift_for_the_former(path: &Path) -> Result<Option<Config>, Error> {
    let Some(lifted) = unlimited_for_the_former(&read(path)?) else {
        return Ok(None);
    };
    write(path, &lifted)?;
    Ok(Some(lifted))
}

#[must_use]
pub fn limited_again(config: &Config) -> Option<Config> {
    config.images_quota_mb.is_none().then(|| Config {
        images_quota_mb: Some(IMAGES_QUOTA_MB),
        ..config.clone()
    })
}

pub fn put_back_after_the_former(path: &Path) -> Result<Option<Config>, Error> {
    let Some(limited) = limited_again(&read(path)?) else {
        return Ok(None);
    };
    write(path, &limited)?;
    Ok(Some(limited))
}

#[must_use]
pub fn at(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

fn parsed(said: &str) -> Result<Config, toml::de::Error> {
    let mut kept: Config = toml::from_str(said)?;
    for kind in rules::once_unsaved(&toml::from_str(said)?, &kept.rules) {
        if !kept.hidden_chips.iter().any(|one| one == kind.as_str()) {
            kept.hidden_chips.push(kind.as_str().to_owned());
        }
    }
    Ok(kept)
}

pub fn read(path: &Path) -> Result<Config, Error> {
    let said = match std::fs::read_to_string(path) {
        Ok(said) => said,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(why) => return Err(why.into()),
    };
    Ok(parsed(&said)?.revised().sane())
}

pub fn revise(path: &Path) -> Result<bool, Error> {
    let said = match std::fs::read_to_string(path) {
        Ok(said) => said,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(why) => return Err(why.into()),
    };
    let kept = parsed(&said)?;
    if kept.revised >= REVISED {
        return Ok(false);
    }
    write(path, &kept.revised())?;
    Ok(true)
}

pub fn read_or_reset(path: &Path, at_ms: i64) -> Result<Config, Error> {
    match read(path) {
        Err(Error::Malformed(_)) => reset(path, at_ms),
        Err(Error::File(why)) if why.kind() == std::io::ErrorKind::InvalidData => {
            reset(path, at_ms)
        }
        other => other,
    }
}

fn reset(path: &Path, at_ms: i64) -> Result<Config, Error> {
    let kept = path.with_file_name(format!("config.broken-{at_ms}.toml"));
    std::fs::copy(path, kept)?;
    let fresh = Config {
        keeps_days: None,
        images_quota_mb: None,
        ..Config::default()
    };
    write(path, &fresh)?;
    Ok(fresh)
}

pub fn write(path: &Path, config: &Config) -> Result<(), Error> {
    let said = toml::to_string_pretty(&Config {
        revised: config.revised.max(REVISED),
        ..config.clone().sane()
    })?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    static TURN: AtomicU64 = AtomicU64::new(0);
    let turn = TURN.fetch_add(1, Ordering::Relaxed);
    let meanwhile = path.with_extension(format!("toml.{}.{turn}.new", std::process::id()));
    let wrote = poured(&meanwhile, said.as_bytes()).and_then(|()| renamed(&meanwhile, path));
    if wrote.is_err() {
        let _ = std::fs::remove_file(&meanwhile);
    }
    Ok(wrote?)
}

fn poured(meanwhile: &Path, said: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(meanwhile)?;
    file.write_all(said)?;
    file.sync_all()
}

fn renamed(meanwhile: &Path, path: &Path) -> std::io::Result<()> {
    let mut wait = 10;
    for _ in 0..6 {
        match std::fs::rename(meanwhile, path) {
            Ok(()) => return Ok(()),
            Err(why) if !for_a_moment(&why) => return Err(why),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(wait)),
        }
        wait *= 2;
    }
    std::fs::rename(meanwhile, path)
}

fn for_a_moment(why: &std::io::Error) -> bool {
    cfg!(windows) && matches!(why.raw_os_error(), Some(32) | Some(33))
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;
