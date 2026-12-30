//! Button `Catalog` implementation and Metro button constructors.

use iced::widget::button::{Button, Catalog, Status, Style};
use iced::widget::{button, container};
use iced::{Background, Border, Color, Element, Length, Padding};

use crate::theme::{
    BORDER_INTERACTIVE, BORDER_SUBTLE, MetroTheme, RADIUS_NONE, SHADOW_NONE, Semantic, mix_color,
    rgb_hex,
};

/// Strong-typed Metro button classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonClass {
    /// Accent-filled primary action button.
    #[default]
    Primary,
    /// Outlined secondary button (`2px` border).
    Secondary,
    /// Borderless ghost button that subtly highlights on hover.
    Ghost,
    /// Filled semantic danger action button.
    Danger,
    /// Outlined semantic danger button.
    DangerOutline,
    /// Navigation rail item button.
    NavTab {
        /// Whether this tab is currently active.
        active: bool,
        /// Use full accent fill when active (`true`) or subtle tint + left bar (`false`).
        full_fill: bool,
    },
    /// Win8 circular `2px` outlined command button (one of two non-zero radius exceptions).
    CircleCommand,
    /// Compact card footer action button.
    CardAction,
    /// Invisible clickable surface wrapping a `MetroCard` body.
    CardSurface {
        /// Whether the card is currently selected.
        selected: bool,
    },
    /// Large frameless pivot tab button.
    PivotTab {
        /// Whether this pivot tab is active.
        active: bool,
    },
    /// Window chrome control button (minimize, maximize, close).
    WindowControl {
        /// Uses Windows alert red `#E81123` on hover when `true`.
        is_close: bool,
    },
}

impl Catalog for MetroTheme {
    type Class<'a> = ButtonClass;

    fn default<'a>() -> Self::Class<'a> {
        ButtonClass::default()
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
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
            ButtonClass::Primary => match status {
                Status::Active => Style {
                    background: Some(Background::Color(a.base)),
                    text_color: a.on_accent,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Hovered => Style {
                    background: Some(Background::Color(a.hover)),
                    text_color: a.on_accent,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Pressed => Style {
                    background: Some(Background::Color(a.pressed)),
                    text_color: a.on_accent,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Disabled => Style {
                    background: Some(Background::Color(n.border_subtle)),
                    text_color: n.text_disabled,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
            },
            ButtonClass::Secondary => match status {
                Status::Active => Style {
                    background: Some(Background::Color(Color::TRANSPARENT)),
                    text_color: n.text_primary,
                    border: sharp_border(BORDER_INTERACTIVE, n.border_default),
                    ..base
                },
                Status::Hovered => Style {
                    background: Some(Background::Color(n.surface_hover)),
                    text_color: n.text_primary,
                    border: sharp_border(BORDER_INTERACTIVE, a.base),
                    ..base
                },
                Status::Pressed => Style {
                    background: Some(Background::Color(n.surface_pressed)),
                    text_color: n.text_primary,
                    border: sharp_border(BORDER_INTERACTIVE, a.pressed),
                    ..base
                },
                Status::Disabled => Style {
                    background: Some(Background::Color(Color::TRANSPARENT)),
                    text_color: n.text_disabled,
                    border: sharp_border(BORDER_INTERACTIVE, n.border_subtle),
                    ..base
                },
            },
            ButtonClass::Ghost => match status {
                Status::Active => Style {
                    background: None,
                    text_color: n.text_primary,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Hovered => Style {
                    background: Some(Background::Color(n.surface_hover)),
                    text_color: n.text_primary,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Pressed => Style {
                    background: Some(Background::Color(n.surface_pressed)),
                    text_color: n.text_primary,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Disabled => Style {
                    background: None,
                    text_color: n.text_disabled,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
            },
            ButtonClass::Danger => {
                let danger = s.color(Semantic::Danger);
                let fg = s.on_color(Semantic::Danger);
                let hover = if self.is_dark() {
                    mix_color(danger, Color::WHITE, 0.12)
                } else {
                    mix_color(danger, Color::BLACK, 0.10)
                };
                let pressed = mix_color(danger, Color::BLACK, 0.20);
                match status {
                    Status::Active => Style {
                        background: Some(Background::Color(danger)),
                        text_color: fg,
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                    Status::Hovered => Style {
                        background: Some(Background::Color(hover)),
                        text_color: fg,
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                    Status::Pressed => Style {
                        background: Some(Background::Color(pressed)),
                        text_color: fg,
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                    Status::Disabled => Style {
                        background: Some(Background::Color(n.border_subtle)),
                        text_color: n.text_disabled,
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                }
            }
            ButtonClass::DangerOutline => {
                let danger = s.color(Semantic::Danger);
                let danger_subtle = s.subtle(Semantic::Danger);
                match status {
                    Status::Active => Style {
                        background: Some(Background::Color(Color::TRANSPARENT)),
                        text_color: danger,
                        border: sharp_border(BORDER_INTERACTIVE, danger),
                        ..base
                    },
                    Status::Hovered => Style {
                        background: Some(Background::Color(danger_subtle)),
                        text_color: danger,
                        border: sharp_border(BORDER_INTERACTIVE, danger),
                        ..base
                    },
                    Status::Pressed => Style {
                        background: Some(Background::Color(danger)),
                        text_color: s.on_color(Semantic::Danger),
                        border: sharp_border(BORDER_INTERACTIVE, danger),
                        ..base
                    },
                    Status::Disabled => Style {
                        background: None,
                        text_color: n.text_disabled,
                        border: sharp_border(BORDER_INTERACTIVE, n.border_subtle),
                        ..base
                    },
                }
            }
            ButtonClass::NavTab { active, full_fill } => {
                if active && full_fill {
                    match status {
                        Status::Active | Status::Hovered => Style {
                            background: Some(Background::Color(if matches!(status, Status::Hovered) {
                                a.hover
                            } else {
                                a.base
                            })),
                            text_color: a.on_accent,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                        Status::Pressed => Style {
                            background: Some(Background::Color(a.pressed)),
                            text_color: a.on_accent,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                        Status::Disabled => Style {
                            background: Some(Background::Color(n.border_subtle)),
                            text_color: n.text_disabled,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                    }
                } else if active {
                    match status {
                        Status::Active | Status::Hovered => Style {
                            background: Some(Background::Color(a.subtle)),
                            text_color: n.text_primary,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                        Status::Pressed => Style {
                            background: Some(Background::Color(Color {
                                a: 0.24,
                                ..a.base
                            })),
                            text_color: n.text_primary,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                        Status::Disabled => Style {
                            background: None,
                            text_color: n.text_disabled,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                    }
                } else {
                    match status {
                        Status::Active => Style {
                            background: None,
                            text_color: n.text_secondary,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                        Status::Hovered => Style {
                            background: Some(Background::Color(n.surface_hover)),
                            text_color: n.text_primary,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                        Status::Pressed => Style {
                            background: Some(Background::Color(n.surface_pressed)),
                            text_color: n.text_primary,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                        Status::Disabled => Style {
                            background: None,
                            text_color: n.text_disabled,
                            border: sharp_border(0.0, Color::TRANSPARENT),
                            ..base
                        },
                    }
                }
            }
            ButtonClass::CircleCommand => {
                // Intentional Metro circular exception.
                let circle_border = |color: Color| Border {
                    color,
                    width: BORDER_INTERACTIVE,
                    radius: 999.0.into(),
                };
                match status {
                    Status::Active => Style {
                        background: Some(Background::Color(Color::TRANSPARENT)),
                        text_color: n.text_primary,
                        border: circle_border(n.text_primary),
                        ..base
                    },
                    Status::Hovered => Style {
                        background: Some(Background::Color(a.subtle)),
                        text_color: n.text_primary,
                        border: circle_border(a.base),
                        ..base
                    },
                    Status::Pressed => Style {
                        background: Some(Background::Color(a.base)),
                        text_color: a.on_accent,
                        border: circle_border(a.base),
                        ..base
                    },
                    Status::Disabled => Style {
                        background: None,
                        text_color: n.text_disabled,
                        border: circle_border(n.border_subtle),
                        ..base
                    },
                }
            }
            ButtonClass::CardAction => match status {
                Status::Active => Style {
                    background: Some(Background::Color(Color::TRANSPARENT)),
                    text_color: n.text_primary,
                    border: sharp_border(BORDER_SUBTLE, n.border_default),
                    ..base
                },
                Status::Hovered => Style {
                    background: Some(Background::Color(n.surface_hover)),
                    text_color: n.text_primary,
                    border: sharp_border(BORDER_SUBTLE, a.base),
                    ..base
                },
                Status::Pressed => Style {
                    background: Some(Background::Color(a.subtle)),
                    text_color: n.text_primary,
                    border: sharp_border(BORDER_SUBTLE, a.base),
                    ..base
                },
                Status::Disabled => Style {
                    background: None,
                    text_color: n.text_disabled,
                    border: sharp_border(BORDER_SUBTLE, n.border_subtle),
                    ..base
                },
            },
            ButtonClass::CardSurface { selected } => match status {
                Status::Active => Style {
                    background: Some(Background::Color(if selected {
                        mix_color(n.surface, a.base, 0.06)
                    } else {
                        n.surface
                    })),
                    text_color: n.text_primary,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Hovered => Style {
                    background: Some(Background::Color(n.surface_hover)),
                    text_color: n.text_primary,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Pressed => Style {
                    background: Some(Background::Color(n.surface_pressed)),
                    text_color: n.text_primary,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Disabled => Style {
                    background: Some(Background::Color(n.surface)),
                    text_color: n.text_disabled,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
            },
            ButtonClass::PivotTab { active } => match status {
                Status::Active => Style {
                    background: None,
                    text_color: if active {
                        n.text_primary
                    } else {
                        n.text_muted
                    },
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Hovered => Style {
                    background: None,
                    text_color: if active {
                        n.text_primary
                    } else {
                        n.text_secondary
                    },
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Pressed => Style {
                    background: None,
                    text_color: a.base,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
                Status::Disabled => Style {
                    background: None,
                    text_color: n.text_disabled,
                    border: sharp_border(0.0, Color::TRANSPARENT),
                    ..base
                },
            },
            ButtonClass::WindowControl { is_close } => {
                let close_red = rgb_hex(0xE81123);
                match status {
                    Status::Active => Style {
                        background: None,
                        text_color: n.text_secondary,
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                    Status::Hovered => Style {
                        background: Some(Background::Color(if is_close {
                            close_red
                        } else {
                            n.surface_hover
                        })),
                        text_color: if is_close {
                            Color::WHITE
                        } else {
                            n.text_primary
                        },
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                    Status::Pressed => Style {
                        background: Some(Background::Color(if is_close {
                            mix_color(close_red, Color::BLACK, 0.18)
                        } else {
                            n.surface_pressed
                        })),
                        text_color: if is_close {
                            Color::WHITE
                        } else {
                            n.text_primary
                        },
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                    Status::Disabled => Style {
                        background: None,
                        text_color: n.text_disabled,
                        border: sharp_border(0.0, Color::TRANSPARENT),
                        ..base
                    },
                }
            }
        }
    }
}

/// Creates a primary accent-filled Metro button.
pub fn primary<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Button<'a, Message, MetroTheme> {
    button(content)
        .class(ButtonClass::Primary)
        .padding(Padding::from([8, 16]))
}

/// Creates a secondary `2px`-outlined Metro button.
pub fn secondary<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Button<'a, Message, MetroTheme> {
    button(content)
        .class(ButtonClass::Secondary)
        .padding(Padding::from([8, 16]))
}

/// Creates a borderless ghost Metro button.
pub fn ghost<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Button<'a, Message, MetroTheme> {
    button(content)
        .class(ButtonClass::Ghost)
        .padding(Padding::from([8, 16]))
}

/// Creates a semantic danger Metro button.
pub fn danger<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Button<'a, Message, MetroTheme> {
    button(content)
        .class(ButtonClass::Danger)
        .padding(Padding::from([8, 16]))
}

/// Creates a semantic danger outlined (`2px` border) Metro button.
pub fn danger_outline<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Button<'a, Message, MetroTheme> {
    button(content)
        .class(ButtonClass::DangerOutline)
        .padding(Padding::from([8, 16]))
}

/// Creates a Win8 circular `2px`-outlined command button (`40 × 40px` default) with centered content.
pub fn circle_command<'a, Message: 'a>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Button<'a, Message, MetroTheme> {
    button(
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .class(ButtonClass::CircleCommand)
    .width(40.0)
    .height(40.0)
    .padding(0)
}

/// Creates a compact card footer action button.
pub fn card_action<'a, Message>(
    content: impl Into<Element<'a, Message, MetroTheme>>,
) -> Button<'a, Message, MetroTheme> {
    button(content)
        .class(ButtonClass::CardAction)
        .padding(Padding::from([5, 12]))
}
