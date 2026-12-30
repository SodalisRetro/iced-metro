//! Layer 1: `iced 0.14` `Catalog` trait implementations for [`MetroTheme`].

pub mod button;
pub mod checkbox;
pub mod container;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod pick_list;
pub mod progress_bar;
pub mod radio;
pub mod rule;
pub mod scrollable;
pub mod slider;
#[cfg(feature = "svg")]
pub mod svg;
pub mod table;
pub mod text_input;
pub mod toggler;

use iced::widget::text;
use iced::Color;

use crate::theme::{MetroTheme, Semantic};

/// Text style classes for [`MetroTheme`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum TextClass {
    /// Inherit text color from the parent container.
    #[default]
    Default,
    /// Primary foreground text color.
    Primary,
    /// Secondary metadata text color.
    Secondary,
    /// Muted helper/placeholder text color.
    Muted,
    /// Disabled text color.
    Disabled,
    /// Accent color text.
    Accent,
    /// Contrast text suitable on top of `accent.base`.
    OnAccent,
    /// Semantic role text color.
    Semantic(Semantic),
    /// Explicit custom text color.
    Custom(Color),
}

impl text::Catalog for MetroTheme {
    type Class<'a> = TextClass;

    fn default<'a>() -> Self::Class<'a> {
        TextClass::Default
    }

    fn style(&self, class: &Self::Class<'_>) -> text::Style {
        let color = match *class {
            TextClass::Default => None,
            TextClass::Primary => Some(self.neutral().text_primary),
            TextClass::Secondary => Some(self.neutral().text_secondary),
            TextClass::Muted => Some(self.neutral().text_muted),
            TextClass::Disabled => Some(self.neutral().text_disabled),
            TextClass::Accent => Some(self.accent().base),
            TextClass::OnAccent => Some(self.accent().on_accent),
            TextClass::Semantic(s) => Some(self.semantic().color(s)),
            TextClass::Custom(c) => Some(c),
        };
        text::Style { color }
    }
}
