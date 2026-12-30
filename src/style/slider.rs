//! Slider `Catalog` implementation with sharp rectangular Metro tracks and handles.

use iced::widget::slider::{Catalog, Handle, HandleShape, Rail, Status, Style};
use iced::{Background, Border, Color};

use crate::theme::{MetroTheme, RADIUS_NONE};

/// Strong-typed Metro slider classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SliderClass {
    /// Sharp rectangular track and handle.
    #[default]
    Default,
}

impl Catalog for MetroTheme {
    type Class<'a> = SliderClass;

    fn default<'a>() -> Self::Class<'a> {
        SliderClass::default()
    }

    fn style(&self, _class: &Self::Class<'_>, status: Status) -> Style {
        let n = self.neutral();
        let a = self.accent();

        let (active_track, handle_bg) = match status {
            Status::Active => (a.base, a.base),
            Status::Hovered => (a.hover, a.hover),
            Status::Dragged => (a.pressed, a.hover),
        };

        Style {
            rail: Rail {
                backgrounds: (
                    Background::Color(active_track),
                    Background::Color(n.border_default),
                ),
                width: 4.0,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: RADIUS_NONE.into(),
                },
            },
            handle: Handle {
                shape: HandleShape::Rectangle {
                    width: 8,
                    border_radius: RADIUS_NONE.into(),
                },
                background: Background::Color(handle_bg),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        }
    }
}
