//! Practical Metro card (`MetroCard`) with accent strip and Win8 multi-select corner triangle.

use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry, Path, Stroke};
use iced::widget::{Space, button, column, container, row, stack};
use iced::{Color, Element, Length, Padding, Point, Rectangle, Renderer};

use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::theme::{ACCENT_STRIP_WIDTH, BORDER_INTERACTIVE, BORDER_SUBTLE, MetroTheme};

/// Edge along which the `4px` product/category accent strip is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StripEdge {
    /// Left vertical edge (default).
    #[default]
    Left,
    /// Top horizontal edge.
    Top,
}

/// Selection indicator style rendered in the top-right corner of a [`MetroCard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectionIndicator {
    /// Classic Windows 8.0 top-right corner triangle (shown only when selected).
    #[default]
    CornerTriangle,
    /// Windows 8.1 / UWP top-right sharp square checkbox (hollow in selection mode, filled when selected).
    CheckBox,
}

/// Practical flat Metro card with optional accent strip, selection indicator,
/// clickable header/body region, progress slot, and separate bottom actions row.
pub struct MetroCard<'a, Message> {
    accent_strip: Option<Color>,
    strip_edge: StripEdge,
    selection_indicator: SelectionIndicator,
    selection_mode: bool,
    selected: bool,
    header: Option<Element<'a, Message, MetroTheme>>,
    body: Option<Element<'a, Message, MetroTheme>>,
    progress: Option<Element<'a, Message, MetroTheme>>,
    actions: Option<Element<'a, Message, MetroTheme>>,
    on_press: Option<Message>,
    on_right_press: Option<Message>,
}

impl<'a, Message: Clone + 'a> Default for MetroCard<'a, Message> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, Message: Clone + 'a> MetroCard<'a, Message> {
    /// Creates an empty [`MetroCard`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            accent_strip: None,
            strip_edge: StripEdge::Left,
            selection_indicator: SelectionIndicator::CornerTriangle,
            selection_mode: false,
            selected: false,
            header: None,
            body: None,
            progress: None,
            actions: None,
            on_press: None,
            on_right_press: None,
        }
    }

    /// Sets the `4px` identification accent strip color.
    #[must_use]
    pub fn accent_strip(mut self, color: Color) -> Self {
        self.accent_strip = Some(color);
        self
    }

    /// Sets the edge on which the accent strip is rendered.
    #[must_use]
    pub fn strip_edge(mut self, edge: StripEdge) -> Self {
        self.strip_edge = edge;
        self
    }

    /// Sets the selection indicator style (`CornerTriangle` or `CheckBox`).
    #[must_use]
    pub fn selection_indicator(mut self, indicator: SelectionIndicator) -> Self {
        self.selection_indicator = indicator;
        self
    }

    /// Shows the hollow `CheckBox` indicator while multi-select mode is active.
    #[must_use]
    pub fn selection_mode(mut self, active: bool) -> Self {
        self.selection_mode = active;
        self
    }

    /// Marks the card as selected (`2px accent` border + selection indicator).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets the header slot (title, subtitle, badges).
    #[must_use]
    pub fn header(mut self, header: impl Into<Element<'a, Message, MetroTheme>>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the body metadata slot.
    #[must_use]
    pub fn body(mut self, body: impl Into<Element<'a, Message, MetroTheme>>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Sets an optional inline progress or status slot.
    #[must_use]
    pub fn progress(mut self, progress: impl Into<Element<'a, Message, MetroTheme>>) -> Self {
        self.progress = Some(progress.into());
        self
    }

    /// Sets the bottom action bar slot (kept separate from `on_press` so nested buttons work cleanly).
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Element<'a, Message, MetroTheme>>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Sets the message emitted when clicking the card header/body area.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Sets the message emitted when right-clicking anywhere on the card.
    #[must_use]
    pub fn on_right_press(mut self, message: Message) -> Self {
        self.on_right_press = Some(message);
        self
    }

    /// Renders this [`MetroCard`] into an [`Element`].
    pub fn view(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme> {
        let strip_pad_left = if self.accent_strip.is_some() && self.strip_edge == StripEdge::Left {
            ACCENT_STRIP_WIDTH
        } else {
            0.0
        };
        let strip_pad_top = if self.accent_strip.is_some() && self.strip_edge == StripEdge::Top {
            ACCENT_STRIP_WIDTH
        } else {
            0.0
        };

        let mut upper_col = column![].spacing(8).width(Length::Fill);
        if let Some(header) = self.header {
            upper_col = upper_col.push(header);
        }
        if let Some(body) = self.body {
            upper_col = upper_col.push(body);
        }
        if let Some(progress) = self.progress {
            upper_col = upper_col.push(progress);
        }

        let show_checkbox = self.selection_indicator == SelectionIndicator::CheckBox
            && (self.selection_mode || self.selected);

        let upper_padding = Padding {
            top: 14.0 + strip_pad_top,
            right: if show_checkbox { 40.0 } else { 14.0 },
            bottom: if self.actions.is_some() { 10.0 } else { 14.0 },
            left: 14.0 + strip_pad_left,
        };

        let upper_area: Element<'a, Message, MetroTheme> = if let Some(msg) = self.on_press {
            button(upper_col)
                .class(ButtonClass::CardSurface {
                    selected: self.selected,
                })
                .width(Length::Fill)
                .padding(upper_padding)
                .on_press(msg)
                .into()
        } else {
            container(upper_col)
                .width(Length::Fill)
                .padding(upper_padding)
                .into()
        };

        let mut card_col = column![upper_area].width(Length::Fill);

        if let Some(actions) = self.actions {
            card_col = card_col.push(
                container(
                    row![actions]
                        .width(Length::Fill)
                        .align_y(iced::Alignment::Center),
                )
                .width(Length::Fill)
                .padding(Padding {
                    top: 0.0,
                    right: 14.0,
                    bottom: 12.0,
                    left: 14.0 + strip_pad_left,
                }),
            );
        }

        let border_inset = if self.selected {
            BORDER_INTERACTIVE
        } else {
            BORDER_SUBTLE
        };
        let extra = (BORDER_INTERACTIVE - border_inset).max(0.0);

        let mut layers: Vec<Element<'a, Message, MetroTheme>> = vec![
            container(card_col)
                .width(Length::Fill)
                .padding(extra)
                .into(),
        ];

        if let Some(strip_color) = self.accent_strip {
            let strip = match self.strip_edge {
                StripEdge::Left => container(Space::new().width(0).height(0))
                    .width(ACCENT_STRIP_WIDTH)
                    .height(Length::Fill)
                    .class(ContainerClass::AccentStrip(strip_color)),
                StripEdge::Top => container(Space::new().width(0).height(0))
                    .width(Length::Fill)
                    .height(ACCENT_STRIP_WIDTH)
                    .class(ContainerClass::AccentStrip(strip_color)),
            };
            layers.push(strip.into());
        }

        if show_checkbox {
            let checkbox = SelectionCheckBox {
                selected: self.selected,
                fill: theme.accent().base,
                check: theme.accent().on_accent,
                hollow_fill: theme.neutral().surface,
                hollow_border: theme.neutral().border_strong,
            };
            layers.push(
                container(
                    Canvas::new(checkbox)
                        .width(Length::Fixed(20.0))
                        .height(Length::Fixed(20.0)),
                )
                .width(Length::Fill)
                .padding(Padding {
                    top: 10.0 + extra,
                    right: 10.0 + extra,
                    bottom: 0.0,
                    left: 0.0,
                })
                .align_x(iced::alignment::Horizontal::Right)
                .into(),
            );
        } else if self.selected {
            let corner = SelectionCorner {
                fill: theme.accent().base,
                check: theme.accent().on_accent,
            };
            layers.push(
                container(
                    Canvas::new(corner)
                        .width(Length::Fixed(30.0))
                        .height(Length::Fixed(30.0)),
                )
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Right)
                .into(),
            );
        }

        let class = if self.selected {
            ContainerClass::CardSelected
        } else {
            ContainerClass::Card
        };

        let card_container = container(stack(layers))
            .width(Length::Fill)
            .padding(border_inset)
            .class(class);

        if let Some(msg) = self.on_right_press {
            iced::widget::mouse_area(card_container)
                .on_right_press(msg)
                .into()
        } else {
            card_container.into()
        }
    }
}

struct SelectionCorner {
    fill: Color,
    check: Color,
}

impl<Message> canvas::Program<Message, MetroTheme> for SelectionCorner {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &MetroTheme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;

        let triangle = Path::new(|builder| {
            builder.move_to(Point::new(0.0, -1.0));
            builder.line_to(Point::new(w + 1.0, -1.0));
            builder.line_to(Point::new(w + 1.0, h));
            builder.close();
        });
        frame.fill(&triangle, self.fill);

        let check = Path::new(|builder| {
            builder.move_to(Point::new(w * 0.50, h * 0.30));
            builder.line_to(Point::new(w * 0.64, h * 0.44));
            builder.line_to(Point::new(w * 0.88, h * 0.18));
        });
        frame.stroke(
            &check,
            Stroke::default()
                .with_color(self.check)
                .with_width(2.0),
        );

        vec![frame.into_geometry()]
    }
}

struct SelectionCheckBox {
    selected: bool,
    fill: Color,
    check: Color,
    hollow_fill: Color,
    hollow_border: Color,
}

impl<Message> canvas::Program<Message, MetroTheme> for SelectionCheckBox {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &MetroTheme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;

        if self.selected {
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), self.fill);
            let check = Path::new(|builder| {
                builder.move_to(Point::new(w * (4.5 / 20.0), h * (10.2 / 20.0)));
                builder.line_to(Point::new(w * (8.3 / 20.0), h * (14.0 / 20.0)));
                builder.line_to(Point::new(w * (15.6 / 20.0), h * (6.2 / 20.0)));
            });
            frame.stroke(
                &check,
                Stroke::default()
                    .with_color(self.check)
                    .with_width(2.0),
            );
        } else {
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), self.hollow_fill);
            let rect = Path::rectangle(
                Point::new(1.0, 1.0),
                iced::Size::new((w - 2.0).max(0.0), (h - 2.0).max(0.0)),
            );
            frame.stroke(
                &rect,
                Stroke::default()
                    .with_color(self.hollow_border)
                    .with_width(2.0),
            );
        }

        vec![frame.into_geometry()]
    }
}
