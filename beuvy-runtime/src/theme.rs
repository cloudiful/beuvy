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
    pub warning: Color,
    pub track: Color,
    pub border: Color,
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
            warning: Color::srgb_u8(234, 151, 38),
            track: Color::srgb_u8(205, 215, 230),
            border: Color::srgb_u8(220, 227, 238),
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct ComponentStyle {
    pub background: Option<Color>,
    pub foreground: Option<Color>,
    pub border_color: Option<Color>,
    pub border: Option<UiRect>,
    pub radius: Option<BorderRadius>,
    pub padding: Option<UiRect>,
    pub width: Option<Val>,
    pub height: Option<Val>,
}

impl From<&crate::utility::UtilityStylePatch> for ComponentStyle {
    fn from(patch: &crate::utility::UtilityStylePatch) -> Self {
        let mut node = Node::default();
        style::apply_utility_patch(&mut node, patch);
        let color = |value: &Option<String>| value.as_deref().and_then(style::resolve_color_value);
        Self {
            background: color(&patch.visual.background_color),
            foreground: color(&patch.visual.text_color),
            border_color: color(&patch.visual.border_color),
            border: patch.border.as_ref().map(|_| node.border),
            radius: patch.border_radius.map(|_| node.border_radius),
            padding: patch.padding.as_ref().map(|_| node.padding),
            width: patch.width.map(|_| node.width),
            height: patch.height.map(|_| node.height),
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
