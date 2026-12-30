//! Right-side sliding contextual detail/configuration drawer (`Flyout`).

use iced::widget::{Space, button, column, container, mouse_area, opaque, row, scrollable, stack, text};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::style::rule;
use crate::style::scrollable::ScrollableClass;
use crate::theme::{MetroTheme, TextScale, font_for};
use crate::widget::animation::Transition;

/// Right-side sliding Metro `Flyout` drawer mounted over an `opaque` scrim.
pub struct Flyout<'a, Message> {
    progress: f32,
    width: f32,
    title: String,
    header_actions: Option<Element<'a, Message, MetroTheme>>,
    body: Element<'a, Message, MetroTheme>,
    footer: Option<Element<'a, Message, MetroTheme>>,
    on_close: Message,
    dismiss_on_scrim: bool,
}

impl<'a, Message: Clone + 'a> Flyout<'a, Message> {
    /// Creates a new [`Flyout`] driven by a [`Transition`].
    #[must_use]
    pub fn new(
        transition: &Transition,
        title: impl Into<String>,
        body: impl Into<Element<'a, Message, MetroTheme>>,
        on_close: Message,
    ) -> Self {
        Self {
            progress: transition.progress(),
            width: 380.0,
            title: title.into(),
            header_actions: None,
            body: body.into(),
            footer: None,
            on_close,
            dismiss_on_scrim: true,
        }
    }

    /// Creates a static open/closed [`Flyout`] without animation state.
    #[must_use]
    pub fn static_open(
        open: bool,
        title: impl Into<String>,
        body: impl Into<Element<'a, Message, MetroTheme>>,
        on_close: Message,
    ) -> Self {
        Self {
            progress: if open { 1.0 } else { 0.0 },
            width: 380.0,
            title: title.into(),
            header_actions: None,
            body: body.into(),
            footer: None,
            on_close,
            dismiss_on_scrim: true,
        }
    }

    /// Sets the drawer panel width (spec recommends `340.0–440.0`, default `380.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets optional header actions placed before the close button.
    #[must_use]
    pub fn header_actions(
        mut self,
        actions: impl Into<Element<'a, Message, MetroTheme>>,
    ) -> Self {
        self.header_actions = Some(actions.into());
        self
    }

    /// Sets an optional footer pinned to the bottom of the drawer.
    #[must_use]
    pub fn footer(mut self, footer: impl Into<Element<'a, Message, MetroTheme>>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Controls whether clicking the backdrop scrim emits `on_close` (default `true`).
    #[must_use]
    pub fn dismiss_on_scrim(mut self, dismiss: bool) -> Self {
        self.dismiss_on_scrim = dismiss;
        self
    }

    /// Mounts this drawer on top of `base` content using `stack!` and `opaque`.
    pub fn mount(
        self,
        theme: &MetroTheme,
        base: impl Into<Element<'a, Message, MetroTheme>>,
    ) -> Element<'a, Message, MetroTheme> {
        let base_el = base.into();
        if self.progress <= 0.001 {
            return base_el;
        }

        let scrim_base = theme.neutral().scrim;
        let scrim_color = Color {
            a: scrim_base.a * self.progress.clamp(0.0, 1.0),
            ..scrim_base
        };

        let backdrop_box = container(Space::new().width(Length::Fill).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .class(ContainerClass::CustomBg(scrim_color));

        let backdrop: Element<'a, Message, MetroTheme> = if self.dismiss_on_scrim {
            mouse_area(backdrop_box)
                .on_press(self.on_close.clone())
                .into()
        } else {
            backdrop_box.into()
        };

        let locale = theme.locale();
        let title_scale = TextScale::SectionTitle;

        let mut header_row = row![
            text(self.title)
                .size(title_scale.size())
                .font(font_for(locale, title_scale.weight()))
                .class(TextClass::Primary)
                .width(Length::Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        if let Some(actions) = self.header_actions {
            header_row = header_row.push(actions);
        }

        header_row = header_row.push(
            button(text("×").size(18.0))
                .class(ButtonClass::Ghost)
                .padding(Padding::from([2, 8]))
                .on_press(self.on_close),
        );

        let mut panel_col = column![
            container(header_row)
                .width(Length::Fill)
                .padding(Padding::from([16, 20])),
            rule::divider_h(),
            scrollable(
                container(self.body)
                    .width(Length::Fill)
                    .padding(Padding::from([16, 20])),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .class(ScrollableClass::Default),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        if let Some(footer) = self.footer {
            panel_col = panel_col.push(rule::divider_h());
            panel_col = panel_col.push(
                container(footer)
                    .width(Length::Fill)
                    .padding(Padding::from([12, 20])),
            );
        }

        let visible_width = (self.width * self.progress.clamp(0.0, 1.0)).max(1.0);
        let panel = container(
            row![
                container(Space::new().width(0).height(0))
                    .width(1.0)
                    .height(Length::Fill)
                    .class(ContainerClass::CustomBg(theme.neutral().border_strong)),
                container(panel_col)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .class(ContainerClass::Flyout),
            ]
            .height(Length::Fill),
        )
        .width(Length::Fixed(visible_width))
        .height(Length::Fill)
        .clip(true);

        let overlay = row![
            backdrop,
            opaque(panel),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        stack![base_el, overlay].into()
    }
}
