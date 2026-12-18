use crate::{style, text::FontResource};
use bevy::prelude::*;

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ComponentTheme {
    pub surface: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub success: Color,
    pub track: Color,
}

impl Default for ComponentTheme {
    fn default() -> Self {
        Self {
            surface: style::panel_surface_background().0,
            text: style::text_primary_color(),
            muted: style::text_secondary_color(),
            accent: style::ui_focus_outline_color(),
            on_accent: Color::WHITE,
            danger: Color::srgb_u8(190, 38, 63),
            success: Color::srgb_u8(5, 126, 91),
            track: style::text_disabled_color(),
        }
    }
}

pub fn component_font(fonts: Option<&FontResource>, size: f32) -> TextFont {
    let mut font = fonts
        .and_then(|fonts| fonts.primary_font.clone())
        .map(TextFont::from)
        .unwrap_or_default();
    font.font_size = bevy::text::FontSize::Px(size);
    font
}

impl ComponentTheme {
    pub fn color(&self, variant: &str) -> Color {
        match variant {
            "neutral" => self.muted,
            "danger" => self.danger,
            "success" => self.success,
            _ => self.accent,
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ComponentSize {
    pub fn parse(size: &str) -> Self {
        match size {
            "small" => Self::Small,
            "large" => Self::Large,
            _ => Self::Medium,
        }
    }

    pub fn height(self) -> f32 {
        match self {
            Self::Small => 24.0,
            Self::Medium => 32.0,
            Self::Large => 40.0,
        }
    }

    pub fn padding(self) -> f32 {
        self.height() / 4.0
    }
}
