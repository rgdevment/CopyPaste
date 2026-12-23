use crate::say::Language;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub language: Language,
    pub theme: cp_config::Theme,
    pub hides: bool,
    pub one_click: bool,
    pub where_left: bool,
    pub private_for: cp_config::PrivateFor,
    pub thumbs: cp_config::ThumbQuality,
    pub look: Look,
    pub chips: Chips,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chips {
    pub by_hand: bool,
    pub order: Vec<String>,
    pub hidden: Vec<String>,
    pub own: Vec<String>,
}

pub fn chips_of(config: &cp_config::Config) -> Chips {
    Chips {
        by_hand: config.chips_order == cp_config::ChipsOrder::ByHand,
        order: config.chips.clone(),
        hidden: config.hidden_chips.clone(),
        own: config.own_tags.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub size: cp_config::TextSize,
    pub density: cp_config::Density,
    pub accent: cp_config::Accent,
    pub font: String,
    pub mono: String,
    pub panel_size: cp_config::PanelSize,
    pub contrast: bool,
    pub own_contrast: bool,
    pub colors: cp_config::look::Colors,
    pub bubble: Bubble,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bubble {
    pub on: bool,
    pub color: cp_config::BubbleColor,
    pub shape: cp_config::BubbleShape,
    pub size: cp_config::BubbleSize,
}

impl Default for Bubble {
    fn default() -> Self {
        bubble_of(&cp_config::Config::default())
    }
}

pub fn bubble_of(config: &cp_config::Config) -> Bubble {
    Bubble {
        on: config.bubble,
        color: config.bubble_color,
        shape: config.bubble_shape,
        size: config.bubble_size,
    }
}

impl Default for Look {
    fn default() -> Self {
        let fonts = cp_config::look::fonts_here();
        Self {
            size: cp_config::TextSize::default(),
            density: cp_config::Density::default(),
            accent: cp_config::Accent::default(),
            font: fonts.text.family.to_owned(),
            mono: fonts.code.family.to_owned(),
            panel_size: cp_config::PanelSize::default(),
            contrast: false,
            own_contrast: false,
            colors: cp_config::look::Colors::default(),
            bubble: Bubble::default(),
        }
    }
}

pub fn look_of(config: &cp_config::Config, fonts: &cp_config::look::Choices) -> Look {
    Look {
        size: config.text_size,
        density: config.density,
        accent: config.accent,
        font: fonts.text_family(config.font.as_deref()).to_owned(),
        mono: fonts.code_family(config.code_font.as_deref()).to_owned(),
        panel_size: config.panel_size,
        contrast: config.high_contrast,
        own_contrast: config.high_contrast,
        colors: config.colors,
        bubble: bubble_of(config),
    }
}

impl Kept {
    pub fn light(&self, the_system_is_light: bool) -> bool {
        light_for(self.theme, the_system_is_light)
    }

    pub fn following(mut self, the_system_wants_contrast: bool) -> Self {
        self.look.contrast = self.look.own_contrast || the_system_wants_contrast;
        self
    }
}

#[derive(Clone)]
pub struct Shelf {
    kept: Arc<Mutex<Kept>>,
    fonts: Arc<cp_config::look::Choices>,
}

impl Shelf {
    pub fn new(kept: Kept, fonts: cp_config::look::Choices) -> Self {
        Self {
            kept: Arc::new(Mutex::new(kept)),
            fonts: Arc::new(fonts),
        }
    }

    pub fn get(&self) -> Kept {
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .following(crate::here::system_wants_contrast())
    }

    pub fn set(&self, kept: Kept) {
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = kept;
    }

    pub fn renew(&self) -> Kept {
        self.renew_from(crate::here::data_dir().as_deref())
            .following(crate::here::system_wants_contrast())
    }

    pub fn renew_from(&self, dir: Option<&std::path::Path>) -> Kept {
        let kept = read_from(dir, &self.fonts);
        self.set(kept.clone());
        kept
    }
}

pub fn light_for(asked: cp_config::Theme, the_system_is_light: bool) -> bool {
    match asked {
        cp_config::Theme::Light => true,
        cp_config::Theme::Dark => false,
        cp_config::Theme::System => the_system_is_light,
    }
}

pub fn resolve(config: Option<&cp_config::Config>, fonts: &cp_config::look::Choices) -> Kept {
    Kept {
        language: crate::say::language_for(config.and_then(|kept| kept.locale.as_deref())),
        theme: config.map_or(cp_config::Theme::System, |kept| kept.theme),
        hides: config.is_none_or(|kept| kept.hides_when_left),
        one_click: config.is_none_or(|kept| kept.paste_with == cp_config::PasteWith::SingleClick),
        where_left: config.is_some_and(|kept| kept.opens_at == cp_config::OpensAt::WhereLeft),
        private_for: crate::private::chosen(config),
        thumbs: config.map_or_else(cp_config::ThumbQuality::default, |kept| kept.thumb_quality),
        look: look_of(config.unwrap_or(&cp_config::Config::default()), fonts),
        chips: config.map(chips_of).unwrap_or_default(),
    }
}

pub fn read(fonts: &cp_config::look::Choices) -> Kept {
    read_from(crate::here::data_dir().as_deref(), fonts)
        .following(crate::here::system_wants_contrast())
}

pub fn read_from(dir: Option<&std::path::Path>, fonts: &cp_config::look::Choices) -> Kept {
    let config = dir.and_then(|dir| cp_config::read(&cp_config::at(dir)).ok());
    resolve(config.as_ref(), fonts)
}

#[cfg(test)]
#[path = "kept_test.rs"]
mod tests;
