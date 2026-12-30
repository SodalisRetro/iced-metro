//! Rule `Catalog` implementation for flat `1px` structural dividers.

use iced::widget::rule::{Catalog, FillMode, Rule, Style, horizontal, vertical};

use crate::theme::{BORDER_SUBTLE, MetroTheme, RADIUS_NONE};

/// Strong-typed Metro rule classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RuleClass {
    /// Standard `border_default` divider line.
    #[default]
    Default,
    /// Weak `border_subtle` divider line.
    Subtle,
    /// Accent divider line.
    Accent,
}

impl Catalog for MetroTheme {
    type Class<'a> = RuleClass;

    fn default<'a>() -> Self::Class<'a> {
        RuleClass::default()
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        let color = match class {
            RuleClass::Default => self.neutral().border_default,
            RuleClass::Subtle => self.neutral().border_subtle,
            RuleClass::Accent => self.accent().base,
        };

        Style {
            color,
            radius: RADIUS_NONE.into(),
            fill_mode: FillMode::Full,
            snap: true,
        }
    }
}

/// Creates a `1px` subtle horizontal divider rule.
#[must_use]
pub fn divider_h<'a>() -> Rule<'a, MetroTheme> {
    horizontal(BORDER_SUBTLE).class(RuleClass::Subtle)
}

/// Creates a `1px` subtle vertical divider rule.
#[must_use]
pub fn divider_v<'a>() -> Rule<'a, MetroTheme> {
    vertical(BORDER_SUBTLE).class(RuleClass::Subtle)
}
