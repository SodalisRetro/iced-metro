//! Markdown `Catalog` and settings helper mapping Markdown elements to [`MetroTheme`].

use iced::widget::markdown::{Catalog, Highlight, Settings, Style};
use iced::{Background, Border, Font, Padding};

use crate::style::container::ContainerClass;
use crate::theme::{BORDER_SUBTLE, MetroTheme, RADIUS_NONE, TextScale, font_for};

impl Catalog for MetroTheme {
    fn code_block<'a>() -> <Self as iced::widget::container::Catalog>::Class<'a> {
        ContainerClass::Rail
    }
}

/// Builds Metro-styled [`markdown::Settings`] derived from `theme`.
#[must_use]
pub fn settings(theme: &MetroTheme) -> Settings {
    let n = theme.neutral();
    let a = theme.accent();
    let body = TextScale::Body.size();

    let style = Style {
        font: font_for(theme.locale(), TextScale::Body.weight()),
        inline_code_highlight: Highlight {
            background: Background::Color(n.rail),
            border: Border {
                color: n.border_subtle,
                width: BORDER_SUBTLE,
                radius: RADIUS_NONE.into(),
            },
        },
        inline_code_padding: Padding::from([1, 4]),
        inline_code_color: n.text_primary,
        inline_code_font: Font::MONOSPACE,
        code_block_font: Font::MONOSPACE,
        link_color: a.base,
    };

    Settings {
        text_size: body.into(),
        h1_size: TextScale::PageTitle.size().into(),
        h2_size: 22.0.into(),
        h3_size: TextScale::Pivot.size().into(),
        h4_size: TextScale::SectionTitle.size().into(),
        h5_size: TextScale::CardTitle.size().into(),
        h6_size: body.into(),
        code_size: 13.0.into(),
        spacing: 12.0.into(),
        style,
    }
}
