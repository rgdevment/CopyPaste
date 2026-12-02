#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Language {
    Spanish,
    #[default]
    English,
    Chinese,
}

impl Language {
    pub fn for_locale(locale: &str) -> Self {
        let normalized = locale.to_ascii_lowercase().replace('_', "-");
        match normalized.split('-').next() {
            Some("es") => Self::Spanish,
            Some("zh") => Self::Chinese,
            _ => Self::English,
        }
    }

    pub fn pick(self, es: &'static str, en: &'static str, zh: &'static str) -> &'static str {
        match self {
            Self::Spanish => es,
            Self::English => en,
            Self::Chinese => zh,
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
