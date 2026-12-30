//! TextInput `Catalog` implementation with sharp `2px` Metro borders.

use iced::widget::text_input::{Catalog, Status, Style};
use iced::{Background, Border, Color};

use crate::theme::{BORDER_INTERACTIVE, BORDER_SUBTLE, MetroTheme, RADIUS_NONE};

/// Strong-typed Metro text input classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextInputClass {
    /// Standard framed input with `2px` sharp border.
    #[default]
    Default,
    /// Inline input with subtle border until hovered or focused.
    Inline,
}

impl Catalog for MetroTheme {
    type Class<'a> = TextInputClass;

    fn default<'a>() -> Self::Class<'a> {
        TextInputClass::default()
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        let n = self.neutral();
        let a = self.accent();

        let (resting_width, resting_color) = match class {
            TextInputClass::Default => (BORDER_INTERACTIVE, n.border_default),
            TextInputClass::Inline => (BORDER_SUBTLE, n.border_subtle),
        };

        let (background, border, value, placeholder, icon) = match status {
            Status::Active => (
                n.surface,
                Border {
                    color: resting_color,
                    width: resting_width,
                    radius: RADIUS_NONE.into(),
                },
                n.text_primary,
                n.text_muted,
                n.text_secondary,
            ),
            Status::Hovered => (
                n.surface_hover,
                Border {
                    color: n.border_strong,
                    width: BORDER_INTERACTIVE,
                    radius: RADIUS_NONE.into(),
                },
                n.text_primary,
                n.text_muted,
                n.text_primary,
            ),
            Status::Focused { .. } => (
                n.surface,
                Border {
                    color: a.base,
                    width: BORDER_INTERACTIVE,
                    radius: RADIUS_NONE.into(),
                },
                n.text_primary,
                n.text_muted,
                a.base,
            ),
            Status::Disabled => (
                n.rail,
                Border {
                    color: n.border_subtle,
                    width: resting_width,
                    radius: RADIUS_NONE.into(),
                },
                n.text_disabled,
                n.text_disabled,
                n.text_disabled,
            ),
        };

        Style {
            background: Background::Color(background),
            border,
            icon,
            placeholder,
            value,
            selection: Color { a: 0.35, ..a.base },
        }
    }
}
