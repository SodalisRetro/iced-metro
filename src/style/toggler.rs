//! Classic Windows 8 rectangular `Toggler` `Catalog` implementation.

use iced::widget::toggler::{Catalog, Status, Style};
use iced::widget::{row, text, toggler};
use iced::{Alignment, Background, Element};

use crate::theme::{BORDER_INTERACTIVE, MetroTheme, RADIUS_NONE, TextScale, font_for};

/// Strong-typed Metro toggler classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TogglerClass {
    /// Classic Win8 sharp rectangular switch with `2px` outer border.
    #[default]
    Default,
}

impl Catalog for MetroTheme {
    type Class<'a> = TogglerClass;

    fn default<'a>() -> Self::Class<'a> {
        TogglerClass::default()
    }

    fn style(&self, _class: &Self::Class<'_>, status: Status) -> Style {
        let n = self.neutral();
        let a = self.accent();

        let (background, bg_border, foreground, text_color) = match status {
            Status::Active { is_toggled: true } => (a.base, a.base, a.on_accent, n.text_primary),
            Status::Hovered { is_toggled: true } => (a.hover, a.hover, a.on_accent, n.text_primary),
            Status::Active { is_toggled: false } => {
                (n.surface, n.border_strong, n.text_secondary, n.text_primary)
            }
            Status::Hovered { is_toggled: false } => {
                (n.surface_hover, a.base, n.text_primary, n.text_primary)
            }
            Status::Disabled { is_toggled: true } => (
                n.border_default,
                n.border_default,
                n.text_disabled,
                n.text_disabled,
            ),
            Status::Disabled { is_toggled: false } => (
                n.rail,
                n.border_subtle,
                n.text_disabled,
                n.text_disabled,
            ),
        };

        Style {
            background: Background::Color(background),
            background_border_width: BORDER_INTERACTIVE,
            background_border_color: bg_border,
            foreground: Background::Color(foreground),
            foreground_border_width: 0.0,
            foreground_border_color: iced::Color::TRANSPARENT,
            text_color: Some(text_color),
            border_radius: Some(RADIUS_NONE.into()),
            padding_ratio: 0.14,
        }
    }
}

/// Renders a classic Win8 rectangular toggle switch paired with a localized On/Off state label.
pub fn labeled_toggler<'a, Message: 'a>(
    theme: &MetroTheme,
    is_toggled: bool,
    on_label: impl Into<String>,
    off_label: impl Into<String>,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message, MetroTheme> {
    let state_text = if is_toggled {
        on_label.into()
    } else {
        off_label.into()
    };

    let scale = TextScale::Body;
    row![
        toggler(is_toggled)
            .size(20.0)
            .on_toggle(on_toggle),
        text(state_text)
            .size(scale.size())
            .font(font_for(theme.locale(), scale.weight()))
            .class(if is_toggled {
                crate::style::TextClass::Primary
            } else {
                crate::style::TextClass::Secondary
            }),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}
