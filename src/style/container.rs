//! Container `Catalog` implementation and Metro container constructors.

use iced::widget::container::{Catalog, Container, Style};
use iced::widget::container;
use iced::{Background, Border, Color, Element};

use crate::theme::{
    BORDER_INTERACTIVE, BORDER_SUBTLE, MetroTheme, RADIUS_NONE, SHADOW_NONE, Semantic, mix_color,
};

/// Strong-typed Metro container classes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ContainerClass {
    /// Transparent unstyled container.
    #[default]
    Transparent,
    /// Main content canvas.
    Canvas,
    /// Left vertical navigation rail.
    Rail,
    /// Flat neutral surface block.
    Surface,
    /// Practical Metro card (`surface` + `1px border_default`).
    Card,
    /// Selected Metro card (`2px accent` border).
    CardSelected,
    /// Slide-out flyout drawer (`flyout` + `1px border_strong`).
    Flyout,
    /// Inline semantic notification banner surface.
    Banner(Semantic),
    /// Full-width horizontal `ContentDialog` band.
    DialogBand,
    /// Semi-transparent backdrop scrim for overlays.
    Scrim,
    /// Solid accent/product indicator strip.
    AccentStrip(Color),
    /// Bottom/top AppBar command bar surface.
    CommandBar,
    /// Compact rectangular badge surface.
    Badge {
        /// Fill color of the badge.
        background: Color,
        /// Foreground text color.
        text: Color,
        /// Optional `1px` border color.
        border: Option<Color>,
    },
    /// Optional frameless window chrome bar.
    WindowChrome,
    /// Solid rule/divider color container.
    CustomBg(Color),
}

impl Catalog for MetroTheme {
    type Class<'a> = ContainerClass;

    fn default<'a>() -> Self::Class<'a> {
        ContainerClass::default()
    }

    fn style(&self, class: &Self::Class<'_>) -> Style {
        let n = self.neutral();
        let a = self.accent();
        let s = self.semantic();

        let sharp_border = |width: f32, color: Color| Border {
            color,
            width,
            radius: RADIUS_NONE.into(),
        };

        let base = Style {
            shadow: SHADOW_NONE,
            snap: true,
            ..Style::default()
        };

        match *class {
            ContainerClass::Transparent => base,
            ContainerClass::Canvas => Style {
                background: Some(Background::Color(n.canvas)),
                text_color: Some(n.text_primary),
                ..base
            },
            ContainerClass::Rail => Style {
                background: Some(Background::Color(n.rail)),
                text_color: Some(n.text_primary),
                ..base
            },
            ContainerClass::Surface => Style {
                background: Some(Background::Color(n.surface)),
                text_color: Some(n.text_primary),
                border: sharp_border(BORDER_SUBTLE, n.border_subtle),
                ..base
            },
            ContainerClass::Card => Style {
                background: Some(Background::Color(n.surface)),
                text_color: Some(n.text_primary),
                border: sharp_border(BORDER_SUBTLE, n.border_default),
                ..base
            },
            ContainerClass::CardSelected => Style {
                background: Some(Background::Color(mix_color(n.surface, a.base, 0.06))),
                text_color: Some(n.text_primary),
                border: sharp_border(BORDER_INTERACTIVE, a.base),
                ..base
            },
            ContainerClass::Flyout => Style {
                background: Some(Background::Color(n.flyout)),
                text_color: Some(n.text_primary),
                border: sharp_border(BORDER_SUBTLE, n.border_strong),
                ..base
            },
            ContainerClass::Banner(semantic) => {
                let tint = mix_color(n.surface, s.color(semantic), if self.is_dark() { 0.14 } else { 0.10 });
                Style {
                    background: Some(Background::Color(tint)),
                    text_color: Some(n.text_primary),
                    border: sharp_border(BORDER_SUBTLE, n.border_subtle),
                    ..base
                }
            }
            ContainerClass::DialogBand => Style {
                background: Some(Background::Color(n.flyout)),
                text_color: Some(n.text_primary),
                border: sharp_border(BORDER_SUBTLE, n.border_default),
                ..base
            },
            ContainerClass::Scrim => Style {
                background: Some(Background::Color(n.scrim)),
                ..base
            },
            ContainerClass::AccentStrip(color) => Style {
                background: Some(Background::Color(color)),
                ..base
            },
            ContainerClass::CommandBar => Style {
                background: Some(Background::Color(n.flyout)),
                text_color: Some(n.text_primary),
                border: sharp_border(BORDER_SUBTLE, n.border_strong),
                ..base
            },
            ContainerClass::Badge {
                background,
                text,
                border,
            } => Style {
                background: Some(Background::Color(background)),
                text_color: Some(text),
                border: match border {
                    Some(color) => sharp_border(BORDER_SUBTLE, color),
                    None => sharp_border(0.0, Color::TRANSPARENT),
                },
                ..base
            },
            ContainerClass::WindowChrome => Style {
                background: Some(Background::Color(n.rail)),
                text_color: Some(n.text_primary),
                ..base
            },
            ContainerClass::CustomBg(color) => Style {
                background: Some(Background::Color(color)),
                ..base
            },
        }
    }
}

/// Wraps `content` in a Metro `Canvas` container.
pub fn canvas<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Container<'a, Message, MetroTheme> {
    container(content).class(ContainerClass::Canvas)
}

/// Wraps `content` in a Metro `Rail` container.
pub fn rail<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Container<'a, Message, MetroTheme> {
    container(content).class(ContainerClass::Rail)
}

/// Wraps `content` in a Metro `Surface` container.
pub fn surface<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Container<'a, Message, MetroTheme> {
    container(content).class(ContainerClass::Surface)
}

/// Wraps `content` in a Metro `Card` container.
pub fn card<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Container<'a, Message, MetroTheme> {
    container(content).class(ContainerClass::Card)
}

/// Wraps `content` in a Metro `Flyout` container.
pub fn flyout<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Container<'a, Message, MetroTheme> {
    container(content).class(ContainerClass::Flyout)
}
