//! Checkbox `Catalog` implementation with sharp `2px` Metro frames.

use iced::widget::checkbox::{Catalog, Status, Style};
use iced::{Background, Border};

use crate::theme::{BORDER_INTERACTIVE, MetroTheme, RADIUS_NONE};

/// Strong-typed Metro checkbox classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxClass {
    /// Standard `2px`-bordered sharp square Metro checkbox.
    #[default]
    Default,
}

impl Catalog for MetroTheme {
    type Class<'a> = CheckboxClass;

    fn default<'a>() -> Self::Class<'a> {
        CheckboxClass::default()
    }

    fn style(&self, _class: &Self::Class<'_>, status: Status) -> Style {
        let n = self.neutral();
        let a = self.accent();

        let (background, border_color, icon_color, text_color) = match status {
            Status::Active { is_checked: true } => (a.base, a.base, a.on_accent, n.text_primary),
            Status::Hovered { is_checked: true } => (a.hover, a.hover, a.on_accent, n.text_primary),
            Status::Active { is_checked: false } => {
                (n.surface, n.border_strong, a.on_accent, n.text_primary)
            }
            Status::Hovered { is_checked: false } => {
                (n.surface_hover, a.base, a.on_accent, n.text_primary)
            }
            Status::Disabled { is_checked: true } => (
                n.border_default,
                n.border_default,
                n.text_disabled,
                n.text_disabled,
            ),
            Status::Disabled { is_checked: false } => (
                n.rail,
                n.border_subtle,
                n.text_disabled,
                n.text_disabled,
            ),
        };

        Style {
            background: Background::Color(background),
            icon_color,
            border: Border {
                color: border_color,
                width: BORDER_INTERACTIVE,
                radius: RADIUS_NONE.into(),
            },
            text_color: Some(text_color),
        }
    }
}
