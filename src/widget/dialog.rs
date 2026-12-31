//! Full-width horizontal Windows 8 modal dialog band (`ContentDialog`).

use iced::widget::{Space, button, column, container, mouse_area, opaque, row, stack, text};
use iced::{Alignment, Color, Element, Length, Padding};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::theme::{MetroTheme, Semantic, TextScale, font_for};
use crate::widget::animation::Transition;

/// Full-width horizontal modal confirmation band inspired by Windows 8 Modern UI.
pub struct ContentDialog<'a, Message> {
    progress: f32,
    title: String,
    content: Element<'a, Message, MetroTheme>,
    accent_bar: Option<Semantic>,
    max_width: f32,
    primary_action: Option<(String, Message)>,
    secondary_action: Option<(String, Message)>,
    tertiary_action: Option<(String, Message)>,
    on_dismiss: Option<Message>,
}

impl<'a, Message: Clone + 'a> ContentDialog<'a, Message> {
    /// Creates a new [`ContentDialog`] driven by a [`Transition`].
    #[must_use]
    pub fn new(
        transition: &Transition,
        title: impl Into<String>,
        content: impl Into<Element<'a, Message, MetroTheme>>,
    ) -> Self {
        Self {
            progress: transition.progress(),
            title: title.into(),
            content: content.into(),
            accent_bar: None,
            max_width: 600.0,
            primary_action: None,
            secondary_action: None,
            tertiary_action: None,
            on_dismiss: None,
        }
    }

    /// Creates a static open/closed [`ContentDialog`] without animation state.
    #[must_use]
    pub fn static_open(
        open: bool,
        title: impl Into<String>,
        content: impl Into<Element<'a, Message, MetroTheme>>,
    ) -> Self {
        Self {
            progress: if open { 1.0 } else { 0.0 },
            title: title.into(),
            content: content.into(),
            accent_bar: None,
            max_width: 600.0,
            primary_action: None,
            secondary_action: None,
            tertiary_action: None,
            on_dismiss: None,
        }
    }

    /// Sets an optional top semantic stripe color (`Info`, `Warning`, `Danger`, `Elevated`).
    #[must_use]
    pub fn accent_bar(mut self, semantic: Semantic) -> Self {
        self.accent_bar = Some(semantic);
        self
    }

    /// Sets the centered inner content max width (spec recommends `560.0–640.0`).
    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    /// Sets the primary action button on the band.
    #[must_use]
    pub fn primary_action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.primary_action = Some((label.into(), message));
        self
    }

    /// Sets the secondary action button on the band.
    #[must_use]
    pub fn secondary_action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.secondary_action = Some((label.into(), message));
        self
    }

    /// Sets an optional tertiary (ghost) action button on the band (e.g. Cancel).
    #[must_use]
    pub fn tertiary_action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.tertiary_action = Some((label.into(), message));
        self
    }

    /// Sets a dismiss message triggered when clicking the backdrop scrim.
    #[must_use]
    pub fn on_dismiss(mut self, message: Message) -> Self {
        self.on_dismiss = Some(message);
        self
    }

    /// Mounts the modal dialog band centered above `base` content.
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

        let locale = theme.locale();
        let title_scale = TextScale::Pivot;

        let mut inner_col = column![
            text(self.title)
                .size(title_scale.size())
                .font(font_for(locale, iced::font::Weight::Normal))
                .class(TextClass::Primary),
            self.content,
        ]
        .spacing(16)
        .max_width(self.max_width)
        .width(Length::Fill);

        if self.primary_action.is_some()
            || self.secondary_action.is_some()
            || self.tertiary_action.is_some()
        {
            let mut action_row = row![iced::widget::space::horizontal()]
                .spacing(10)
                .align_y(Alignment::Center);

            if let Some((label, msg)) = self.primary_action {
                let class = if self.accent_bar == Some(Semantic::Danger) {
                    ButtonClass::Danger
                } else {
                    ButtonClass::Primary
                };
                action_row = action_row.push(
                    button(
                        text(label)
                            .size(TextScale::Body.size())
                            .font(font_for(locale, iced::font::Weight::Semibold)),
                    )
                    .class(class)
                    .padding(Padding::from([8, 22]))
                    .on_press(msg),
                );
            }

            if let Some((label, msg)) = self.secondary_action {
                action_row = action_row.push(
                    button(
                        text(label)
                            .size(TextScale::Body.size())
                            .font(font_for(locale, TextScale::Body.weight())),
                    )
                    .class(ButtonClass::Secondary)
                    .padding(Padding::from([6, 20]))
                    .on_press(msg),
                );
            }

            if let Some((label, msg)) = self.tertiary_action {
                action_row = action_row.push(
                    button(
                        text(label)
                            .size(TextScale::Body.size())
                            .font(font_for(locale, TextScale::Body.weight())),
                    )
                    .class(ButtonClass::Ghost)
                    .padding(Padding::from([6, 16]))
                    .on_press(msg),
                );
            }

            inner_col = inner_col.push(action_row);
        }

        let mut band_col = column![].width(Length::Fill);
        if let Some(semantic) = self.accent_bar {
            band_col = band_col.push(
                container(Space::new().width(0).height(0))
                    .width(Length::Fill)
                    .height(4.0)
                    .class(ContainerClass::AccentStrip(theme.semantic().color(semantic))),
            );
        }

        band_col = band_col.push(
            container(inner_col)
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding(Padding::from([28, 32])),
        );

        let band = opaque(
            container(band_col)
                .width(Length::Fill)
                .class(ContainerClass::DialogBand),
        );

        let backdrop = |msg: Option<Message>| -> Element<'a, Message, MetroTheme> {
            let box_el = container(Space::new().width(Length::Fill).height(Length::Fill))
                .width(Length::Fill)
                .height(Length::Fill);
            match msg {
                Some(m) => mouse_area(box_el).on_press(m).into(),
                None => box_el.into(),
            }
        };

        let overlay = container(
            column![
                backdrop(self.on_dismiss.clone()),
                band,
                backdrop(self.on_dismiss),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .class(ContainerClass::CustomBg(scrim_color));

        stack![base_el, opaque(overlay)].into()
    }
}
