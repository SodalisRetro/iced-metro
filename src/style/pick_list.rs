//! PickList and dropdown menu `Catalog` implementations with sharp Metro styling.

use iced::overlay::menu;
use iced::widget::pick_list::{Catalog, Status, Style};
use iced::{Background, Border};

use crate::theme::{BORDER_INTERACTIVE, BORDER_SUBTLE, MetroTheme, RADIUS_NONE, SHADOW_NONE};

/// Strong-typed Metro pick list classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PickListClass {
    /// Standard `2px`-bordered sharp Metro dropdown.
    #[default]
    Default,
}

/// Strong-typed Metro dropdown menu classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuClass {
    /// Flat flyout menu with `1px border_strong`.
    #[default]
    Default,
}

impl menu::Catalog for MetroTheme {
    type Class<'a> = MenuClass;

    fn default<'a>() -> <Self as menu::Catalog>::Class<'a> {
        MenuClass::default()
    }

    fn style(&self, _class: &<Self as menu::Catalog>::Class<'_>) -> menu::Style {
        let n = self.neutral();
        let a = self.accent();

        menu::Style {
            background: Background::Color(n.flyout),
            border: Border {
                color: n.border_strong,
                width: BORDER_SUBTLE,
                radius: RADIUS_NONE.into(),
            },
            text_color: n.text_primary,
            selected_text_color: a.on_accent,
            selected_background: Background::Color(a.base),
            shadow: SHADOW_NONE,
        }
    }
}

impl Catalog for MetroTheme {
    type Class<'a> = PickListClass;

    fn default<'a>() -> <Self as Catalog>::Class<'a> {
        PickListClass::default()
    }

    fn style(&self, _class: &<Self as Catalog>::Class<'_>, status: Status) -> Style {
        let n = self.neutral();
        let a = self.accent();

        let (background, border_color, handle_color) = match status {
            Status::Active => (n.surface, n.border_default, n.text_secondary),
            Status::Hovered => (n.surface_hover, n.border_strong, n.text_primary),
            Status::Opened { .. } => (n.surface, a.base, a.base),
        };

        Style {
            text_color: n.text_primary,
            placeholder_color: n.text_muted,
            handle_color,
            background: Background::Color(background),
            border: Border {
                color: border_color,
                width: BORDER_INTERACTIVE,
                radius: RADIUS_NONE.into(),
            },
        }
    }
}
