//! Inline semantic notification banner (`InfoBar`) with a `4px` left color strip.

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Element, Length, Padding};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::theme::{ACCENT_STRIP_WIDTH, MetroTheme, Semantic, TextScale, font_for};

/// Inline non-blocking notification banner.
pub struct InfoBar<Message> {
    severity: Semantic,
    title: Option<String>,
    message: String,
    action: Option<(String, Message)>,
    on_close: Option<Message>,
}

impl<Message: Clone> InfoBar<Message> {
    /// Creates a new [`InfoBar`] with the specified severity and body message.
    #[must_use]
    pub fn new(severity: Semantic, message: impl Into<String>) -> Self {
        Self {
            severity,
            title: None,
            message: message.into(),
            action: None,
            on_close: None,
        }
    }

    /// Sets an optional bold title above or before the message.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Adds an optional action button on the right side.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action = Some((label.into(), message));
        self
    }

    /// Adds an optional close (`×`) button on the far right.
    #[must_use]
    pub fn on_close(mut self, message: Message) -> Self {
        self.on_close = Some(message);
        self
    }

    /// Converts this [`InfoBar`] into an [`Element`].
    pub fn view<'a>(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme>
    where
        Message: 'a,
    {
        let strip_color = theme.semantic().color(self.severity);
        let locale = theme.locale();

        let body_scale = TextScale::Body;
        let caption_scale = TextScale::Caption;

        let mut text_col = column![].spacing(2);
        if let Some(title) = self.title {
            text_col = text_col.push(
                text(title)
                    .size(body_scale.size())
                    .font(font_for(locale, iced::font::Weight::Semibold))
                    .class(TextClass::Primary),
            );
        }
        text_col = text_col.push(
            text(self.message)
                .size(caption_scale.size() + 1.0)
                .font(font_for(locale, caption_scale.weight()))
                .class(TextClass::Secondary),
        );

        let mut content = row![text_col, space::horizontal()]
            .spacing(12)
            .align_y(Alignment::Center)
            .padding(Padding {
                top: 10.0,
                right: 14.0,
                bottom: 10.0,
                left: 14.0 + ACCENT_STRIP_WIDTH,
            });

        if let Some((label, msg)) = self.action {
            content = content.push(
                button(
                    text(label)
                        .size(caption_scale.size())
                        .font(font_for(locale, iced::font::Weight::Semibold)),
                )
                .class(ButtonClass::CardAction)
                .padding(Padding::from([5, 10]))
                .on_press(msg),
            );
        }

        if let Some(close_msg) = self.on_close {
            content = content.push(
                button(text("×").size(16.0))
                    .class(ButtonClass::Ghost)
                    .padding(Padding::from([2, 8]))
                    .on_press(close_msg),
            );
        }

        let inner = iced::widget::stack![
            container(content).width(Length::Fill),
            container(space::new_empty())
                .width(ACCENT_STRIP_WIDTH)
                .height(Length::Fill)
                .class(ContainerClass::AccentStrip(strip_color)),
        ];

        container(inner)
            .width(Length::Fill)
            .class(ContainerClass::Banner(self.severity))
            .into()
    }
}

/// Helper module for empty space convenience.
mod space {
    pub use iced::widget::space::horizontal;

    pub fn new_empty() -> iced::widget::Space {
        iced::widget::Space::new().width(0).height(0)
    }
}
