//! Optional SVG `Catalog` implementation for theme-aware monochrome and symbolic icons.

use iced::widget::svg::{Catalog, Status, Style};
use iced::Color;

use crate::theme::{MetroTheme, Semantic};

/// Strong-typed Metro SVG icon coloring classes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SvgClass {
    /// Keep the SVG's original colors.
    #[default]
    Default,
    /// Tint with `text_primary`.
    Primary,
    /// Tint with `text_secondary`.
    Secondary,
    /// Tint with `text_muted`.
    Muted,
    /// Tint with `accent.base` (`accent.hover` when hovered).
    Accent,
    /// Tint with `accent.on_accent`.
    OnAccent,
    /// Tint with a semantic role color.
    Semantic(Semantic),
    /// Tint with an explicit custom color.
    Custom(Color),
}

impl Catalog for MetroTheme {
    type Class<'a> = SvgClass;

    fn default<'a>() -> Self::Class<'a> {
        SvgClass::Default
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        let color = match *class {
            SvgClass::Default => None,
            SvgClass::Primary => Some(self.neutral().text_primary),
            SvgClass::Secondary => Some(match status {
                Status::Idle => self.neutral().text_secondary,
                Status::Hovered => self.neutral().text_primary,
            }),
            SvgClass::Muted => Some(self.neutral().text_muted),
            SvgClass::Accent => Some(match status {
                Status::Idle => self.accent().base,
                Status::Hovered => self.accent().hover,
            }),
            SvgClass::OnAccent => Some(self.accent().on_accent),
            SvgClass::Semantic(s) => Some(self.semantic().color(s)),
            SvgClass::Custom(c) => Some(c),
        };
        Style { color }
    }
}
