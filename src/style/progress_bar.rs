//! ProgressBar `Catalog` implementation with sharp slim Metro tracks.

use iced::widget::progress_bar::{Catalog, ProgressBar, Style};
use iced::widget::progress_bar;
use iced::{Background, Border};

use crate::theme::{MetroTheme, PROGRESS_BAR_HEIGHT, RADIUS_NONE, Semantic};

/// Strong-typed Metro progress bar classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressBarClass {
    /// Accent-colored progress bar.
    #[default]
    Default,
    /// Explicit accent-colored progress bar.
    Accent,
    /// Success semantic progress bar.
    Success,
    /// Warning semantic progress bar.
    Warning,
    /// Danger semantic progress bar.
    Danger,
    /// Elevated / UAC semantic progress bar.
    Elevated,
}

impl Catalog for MetroTheme {
    type Class<'a> = ProgressBarClass;

    fn default<'a>() -> Self::Class<'a> {
        ProgressBarClass::default()
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        let n = self.neutral();
        let a = self.accent();
        let s = self.semantic();

        let bar_color = match class {
            ProgressBarClass::Default | ProgressBarClass::Accent => a.base,
            ProgressBarClass::Success => s.color(Semantic::Success),
            ProgressBarClass::Warning => s.color(Semantic::Warning),
            ProgressBarClass::Danger => s.color(Semantic::Danger),
            ProgressBarClass::Elevated => s.color(Semantic::Elevated),
        };

        Style {
            background: Background::Color(n.border_subtle),
            bar: Background::Color(bar_color),
            border: Border {
                color: iced::Color::TRANSPARENT,
                width: 0.0,
                radius: RADIUS_NONE.into(),
            },
        }
    }
}

/// Creates a standard slim (`4.0px`) sharp Metro [`ProgressBar`].
pub fn thin<'a>(
    range: std::ops::RangeInclusive<f32>,
    value: f32,
    class: ProgressBarClass,
) -> ProgressBar<'a, MetroTheme> {
    progress_bar(range, value)
        .girth(PROGRESS_BAR_HEIGHT)
        .class(class)
}
