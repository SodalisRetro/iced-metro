//! Table `Catalog` implementation (required for `markdown::Catalog`).

use iced::widget::table::{Catalog, Style};
use iced::Background;

use crate::theme::MetroTheme;

/// Strong-typed Metro table classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableClass {
    /// Standard `border_subtle` cell separators.
    #[default]
    Default,
}

impl Catalog for MetroTheme {
    type Class<'a> = TableClass;

    fn default<'a>() -> Self::Class<'a> {
        TableClass::default()
    }

    fn style(&self, _class: &Self::Class<'_>) -> Style {
        let separator = Background::Color(self.neutral().border_subtle);
        Style {
            separator_x: separator,
            separator_y: separator,
        }
    }
}
