//! Radio button `Catalog` implementation with high-contrast Metro styling.

use iced::widget::radio::{Catalog, Status, Style};
use iced::Background;

use crate::theme::{BORDER_INTERACTIVE, MetroTheme};

/// Strong-typed Metro radio button classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RadioClass {
    /// High-contrast `2px`-bordered Metro radio button.
    #[default]
    Default,
}

impl Catalog for MetroTheme {
    type Class<'a> = RadioClass;

    fn default<'a>() -> Self::Class<'a> {
        RadioClass::default()
    }

    fn style(&self, _class: &Self::Class<'_>, status: Status) -> Style {
        let n = self.neutral();
        let a = self.accent();

        let (background, border_color, dot_color, text_color) = match status {
            Status::Active { is_selected: true } => (n.surface, a.base, a.base, n.text_primary),
            Status::Hovered { is_selected: true } => {
                (n.surface_hover, a.hover, a.hover, n.text_primary)
            }
            Status::Active { is_selected: false } => {
                (n.surface, n.border_strong, a.base, n.text_primary)
            }
            Status::Hovered { is_selected: false } => {
                (n.surface_hover, a.base, a.base, n.text_primary)
            }
        };

        Style {
            background: Background::Color(background),
            dot_color,
            border_width: BORDER_INTERACTIVE,
            border_color,
            text_color: Some(text_color),
        }
    }
}
