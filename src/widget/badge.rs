//! Compact sharp rectangular status, channel, and permission badge widget.

use iced::widget::{container, text};
use iced::{Color, Element, Padding};

use crate::style::container::ContainerClass;
use crate::theme::{MetroTheme, Semantic, TextScale, contrasting_text_color, font_for, mix_color};

/// Color variant of a [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BadgeVariant {
    /// Neutral surface/muted badge.
    Neutral,
    /// Accent color badge.
    Accent,
    /// Semantic status badge (`Info`, `Success`, `Warning`, `Danger`, `Elevated`).
    Semantic(Semantic),
    /// Custom base color badge.
    Custom(Color),
}

/// Fill style of a [`Badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeStyle {
    /// Solid fill with WCAG-adaptive text contrast.
    #[default]
    Filled,
    /// Transparent fill with `1px` colored outline.
    Outlined,
    /// Low-opacity tint fill with colored text and subtle outline.
    Subtle,
}

/// Renders a sharp rectangular compact badge (`11px SemiBold`, padding `[2, 6]`).
pub fn badge<'a, Message: 'a>(
    theme: &MetroTheme,
    label: impl Into<String>,
    variant: BadgeVariant,
    style: BadgeStyle,
) -> Element<'a, Message, MetroTheme> {
    let n = theme.neutral();
    let a = theme.accent();
    let s = theme.semantic();

    let (bg, fg, border) = match (variant, style) {
        (BadgeVariant::Neutral, BadgeStyle::Filled) => (n.border_default, n.text_primary, None),
        (BadgeVariant::Neutral, BadgeStyle::Outlined) => {
            (Color::TRANSPARENT, n.text_secondary, Some(n.border_default))
        }
        (BadgeVariant::Neutral, BadgeStyle::Subtle) => {
            (n.surface_hover, n.text_secondary, Some(n.border_subtle))
        }
        (BadgeVariant::Accent, BadgeStyle::Filled) => (a.base, a.on_accent, None),
        (BadgeVariant::Accent, BadgeStyle::Outlined) => {
            (Color::TRANSPARENT, a.base, Some(a.base))
        }
        (BadgeVariant::Accent, BadgeStyle::Subtle) => {
            (a.subtle, n.text_primary, Some(mix_color(n.border_subtle, a.base, 0.5)))
        }
        (BadgeVariant::Semantic(sem), BadgeStyle::Filled) => {
            let color = s.color(sem);
            (color, s.on_color(sem), None)
        }
        (BadgeVariant::Semantic(sem), BadgeStyle::Outlined) => {
            let color = s.color(sem);
            (Color::TRANSPARENT, color, Some(color))
        }
        (BadgeVariant::Semantic(sem), BadgeStyle::Subtle) => {
            let color = s.color(sem);
            (
                s.subtle(sem),
                if theme.is_dark() {
                    mix_color(color, Color::WHITE, 0.25)
                } else {
                    color
                },
                Some(Color { a: 0.45, ..color }),
            )
        }
        (BadgeVariant::Custom(color), BadgeStyle::Filled) => {
            (color, contrasting_text_color(color), None)
        }
        (BadgeVariant::Custom(color), BadgeStyle::Outlined) => {
            (Color::TRANSPARENT, color, Some(color))
        }
        (BadgeVariant::Custom(color), BadgeStyle::Subtle) => (
            Color { a: 0.16, ..color },
            if theme.is_dark() {
                mix_color(color, Color::WHITE, 0.25)
            } else {
                mix_color(color, Color::BLACK, 0.20)
            },
            Some(Color { a: 0.45, ..color }),
        ),
    };

    let scale = TextScale::Badge;
    container(
        text(label.into())
            .size(scale.size())
            .font(font_for(theme.locale(), scale.weight()))
            .line_height(iced::widget::text::LineHeight::Relative(scale.line_height())),
    )
    .padding(Padding::from([2, 6]))
    .class(ContainerClass::Badge {
        background: bg,
        text: fg,
        border,
    })
    .into()
}
