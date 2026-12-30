//! Scrollable `Catalog` implementation with slim flat rectangular scrollbars.

use iced::widget::container;
use iced::widget::scrollable::{AutoScroll, Catalog, Rail, Scroller, Status, Style};
use iced::{Background, Border, Color};

use crate::theme::{BORDER_SUBTLE, MetroTheme, RADIUS_NONE, SHADOW_NONE};

/// Strong-typed Metro scrollable classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollableClass {
    /// Slim flat scrollbar with subtle rail track on hover/drag.
    #[default]
    Default,
    /// Ultra-minimal scrollbar with transparent track.
    Minimal,
}

impl Catalog for MetroTheme {
    type Class<'a> = ScrollableClass;

    fn default<'a>() -> Self::Class<'a> {
        ScrollableClass::default()
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        let n = self.neutral();
        let a = self.accent();

        let (is_hovered_any, is_dragged_any) = match status {
            Status::Active { .. } => (false, false),
            Status::Hovered {
                is_horizontal_scrollbar_hovered,
                is_vertical_scrollbar_hovered,
                ..
            } => (
                is_horizontal_scrollbar_hovered || is_vertical_scrollbar_hovered,
                false,
            ),
            Status::Dragged {
                is_horizontal_scrollbar_dragged,
                is_vertical_scrollbar_dragged,
                ..
            } => (
                is_horizontal_scrollbar_dragged || is_vertical_scrollbar_dragged,
                true,
            ),
        };

        let scroller_color = if is_dragged_any {
            a.base
        } else if is_hovered_any {
            n.border_strong
        } else {
            match class {
                ScrollableClass::Default => n.border_default,
                ScrollableClass::Minimal => Color {
                    a: 0.55,
                    ..n.border_default
                },
            }
        };

        let track_bg = match (class, is_hovered_any || is_dragged_any) {
            (ScrollableClass::Minimal, false) => None,
            (ScrollableClass::Minimal, true) => Some(Background::Color(Color {
                a: 0.35,
                ..n.border_subtle
            })),
            (ScrollableClass::Default, false) => None,
            (ScrollableClass::Default, true) => Some(Background::Color(n.border_subtle)),
        };

        let rail = Rail {
            background: track_bg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: RADIUS_NONE.into(),
            },
            scroller: Scroller {
                background: Background::Color(scroller_color),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: RADIUS_NONE.into(),
                },
            },
        };

        Style {
            container: container::Style {
                shadow: SHADOW_NONE,
                snap: true,
                ..container::Style::default()
            },
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll: AutoScroll {
                background: Background::Color(n.flyout),
                border: Border {
                    color: n.border_strong,
                    width: BORDER_SUBTLE,
                    radius: RADIUS_NONE.into(),
                },
                shadow: SHADOW_NONE,
                icon: n.text_primary,
            },
        }
    }
}
