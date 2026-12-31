//! Windows 8 style bottom or top AppBar (`CommandBar`) with `CircleCommand` buttons.

use iced::widget::{Space, button, column, container, opaque, row, stack, text};
use iced::{Alignment, Element, Length, Padding};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::theme::{MetroTheme, TextScale, font_for};

/// Placement edge for a [`CommandBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CommandBarPlacement {
    /// Docked to the bottom edge (default).
    #[default]
    Bottom,
    /// Docked to the top edge.
    Top,
}

/// Icon content rendered inside a circular [`CommandBar`] button.
#[derive(Debug, Clone)]
pub enum CommandIcon {
    /// Short text/Unicode glyph (legacy fallback).
    Glyph(String),
    /// Monochrome SVG bytes tinted to the button foreground and pixel-centered.
    #[cfg(feature = "svg")]
    Svg(&'static [u8]),
}

/// Circular command item displayed inside a [`CommandBar`].
#[derive(Debug, Clone)]
pub struct CommandItem<Message> {
    /// Icon rendered inside the `38 × 38px` circle button.
    pub icon: CommandIcon,
    /// Short label shown beneath the circle button.
    pub label: String,
    /// Message emitted when pressed (`None` renders disabled).
    pub on_press: Option<Message>,
}

impl<Message> CommandItem<Message> {
    /// Creates a new enabled [`CommandItem`] using a text glyph.
    #[must_use]
    pub fn new(icon: impl Into<String>, label: impl Into<String>, on_press: Message) -> Self {
        Self {
            icon: CommandIcon::Glyph(icon.into()),
            label: label.into(),
            on_press: Some(on_press),
        }
    }

    /// Creates a disabled [`CommandItem`] using a text glyph.
    #[must_use]
    pub fn disabled(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            icon: CommandIcon::Glyph(icon.into()),
            label: label.into(),
            on_press: None,
        }
    }

    /// Creates a new enabled [`CommandItem`] using monochrome SVG icon bytes.
    #[cfg(feature = "svg")]
    #[must_use]
    pub fn with_svg(
        svg_bytes: &'static [u8],
        label: impl Into<String>,
        on_press: Message,
    ) -> Self {
        Self {
            icon: CommandIcon::Svg(svg_bytes),
            label: label.into(),
            on_press: Some(on_press),
        }
    }

    /// Creates a disabled [`CommandItem`] using monochrome SVG icon bytes.
    #[cfg(feature = "svg")]
    #[must_use]
    pub fn disabled_svg(svg_bytes: &'static [u8], label: impl Into<String>) -> Self {
        Self {
            icon: CommandIcon::Svg(svg_bytes),
            label: label.into(),
            on_press: None,
        }
    }
}

/// Contextual AppBar / CommandBar overlay hosting circular Metro command buttons.
pub struct CommandBar<'a, Message> {
    visible: bool,
    left_commands: Vec<CommandItem<Message>>,
    left_summary: Option<String>,
    commands: Vec<CommandItem<Message>>,
    placement: CommandBarPlacement,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a, Message: Clone + 'a> CommandBar<'a, Message> {
    /// Creates a new [`CommandBar`].
    #[must_use]
    pub fn new(visible: bool, commands: Vec<CommandItem<Message>>) -> Self {
        Self {
            visible,
            left_commands: Vec::new(),
            left_summary: None,
            commands,
            placement: CommandBarPlacement::Bottom,
            _marker: std::marker::PhantomData,
        }
    }

    /// Sets circular command items displayed on the left edge (e.g. Select All).
    #[must_use]
    pub fn left_commands(mut self, commands: Vec<CommandItem<Message>>) -> Self {
        self.left_commands = commands;
        self
    }

    /// Sets an optional summary string displayed on the left side (e.g. `"已选择 2 项"`).
    #[must_use]
    pub fn left_summary(mut self, summary: impl Into<String>) -> Self {
        self.left_summary = Some(summary.into());
        self
    }

    /// Sets whether the command bar docks to the bottom or top edge.
    #[must_use]
    pub fn placement(mut self, placement: CommandBarPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Mounts this command bar over `base` content when `visible == true`.
    pub fn mount(
        self,
        theme: &MetroTheme,
        base: impl Into<Element<'a, Message, MetroTheme>>,
    ) -> Element<'a, Message, MetroTheme> {
        let base_el = base.into();
        if !self.visible {
            return base_el;
        }

        let locale = theme.locale();
        let body_scale = TextScale::Body;
        let caption_scale = TextScale::Caption;

        let mut bar_row = row![].spacing(18).align_y(Alignment::Center);

        let build_item = |cmd: CommandItem<Message>| -> Element<'a, Message, MetroTheme> {
            let icon_el: Element<'a, Message, MetroTheme> = match cmd.icon {
                CommandIcon::Glyph(g) => text(g).size(16.0).line_height(1.0).into(),
                #[cfg(feature = "svg")]
                CommandIcon::Svg(bytes) => {
                    let svg_class = if cmd.on_press.is_some() {
                        crate::style::svg::SvgClass::Primary
                    } else {
                        crate::style::svg::SvgClass::Custom(theme.neutral().text_disabled)
                    };
                    iced::widget::svg(iced::widget::svg::Handle::from_memory(bytes))
                        .width(Length::Fixed(18.0))
                        .height(Length::Fixed(18.0))
                        .content_fit(iced::ContentFit::Contain)
                        .class(svg_class)
                        .into()
                }
            };

            let mut circle = button(
                container(icon_el)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .class(ButtonClass::CircleCommand)
            .width(38.0)
            .height(38.0)
            .padding(0);

            if let Some(msg) = cmd.on_press {
                circle = circle.on_press(msg);
            }

            column![
                circle,
                text(cmd.label)
                    .size(caption_scale.size())
                    .font(font_for(locale, caption_scale.weight()))
                    .class(TextClass::Secondary),
            ]
            .width(Length::Fixed(76.0))
            .spacing(4)
            .align_x(Alignment::Center)
            .into()
        };

        for cmd in self.left_commands {
            bar_row = bar_row.push(build_item(cmd));
        }

        if let Some(summary) = self.left_summary {
            bar_row = bar_row.push(
                text(summary)
                    .size(body_scale.size())
                    .font(font_for(locale, iced::font::Weight::Semibold))
                    .class(TextClass::Primary),
            );
        }

        bar_row = bar_row.push(iced::widget::space::horizontal());

        for cmd in self.commands {
            bar_row = bar_row.push(build_item(cmd));
        }

        let bar = opaque(
            container(bar_row)
                .width(Length::Fill)
                .padding(Padding::from([10, 24]))
                .class(ContainerClass::CommandBar),
        );

        let spacer = Space::new().width(Length::Fill).height(Length::Fill);
        let overlay = match self.placement {
            CommandBarPlacement::Bottom => column![spacer, bar].height(Length::Fill),
            CommandBarPlacement::Top => column![bar, spacer].height(Length::Fill),
        };

        stack![base_el, overlay].into()
    }
}
