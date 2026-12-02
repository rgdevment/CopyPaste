#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Language {
    Spanish,
    #[default]
    English,
    Chinese,
    TraditionalChinese,
}

impl Language {
    pub fn for_locale(locale: &str) -> Self {
        let normalized = locale.to_ascii_lowercase().replace('_', "-");
        let parts: Vec<&str> = normalized.split('-').collect();
        match parts.first().copied() {
            Some("es") => Self::Spanish,
            Some("zh") => match parts.get(1).copied() {
                Some("hans") => Self::Chinese,
                Some("hant") => Self::TraditionalChinese,
                Some("tw" | "hk" | "mo") => Self::TraditionalChinese,
                _ => Self::Chinese,
            },
            _ => Self::English,
        }
    }

    pub fn pick(
        self,
        es: &'static str,
        en: &'static str,
        zh: &'static str,
        zh_hant: &'static str,
    ) -> &'static str {
        match self {
            Self::Spanish => es,
            Self::English => en,
            Self::Chinese => zh,
            Self::TraditionalChinese => zh_hant,
        }
    }
}

impl From<bool> for Language {
    fn from(english: bool) -> Self {
        if english {
            Self::English
        } else {
            Self::Spanish
        }
    }
}

#[cfg(test)]
#[path = "language_test.rs"]
mod tests;
