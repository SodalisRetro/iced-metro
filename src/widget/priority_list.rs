//! Reorderable priority list container (`PriorityList`).

use std::rc::Rc;

use iced::widget::{button, column, container, row, text, toggler};
use iced::{Alignment, Element, Length, Padding};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::theme::{ACCENT_STRIP_WIDTH, MetroTheme, TextScale, font_for};
use crate::widget::badge::{BadgeStyle, BadgeVariant, badge};

/// Single entry inside a [`PriorityList`].
#[derive(Debug, Clone)]
pub struct PriorityItem<Id> {
    /// Unique identifier for callbacks.
    pub id: Id,
    /// Whether this item is enabled.
    pub enabled: bool,
    /// Primary title label.
    pub title: String,
    /// Optional secondary subtitle or URL summary.
    pub subtitle: Option<String>,
    /// Optional status/latency badge.
    pub badge: Option<(String, BadgeVariant)>,
}

impl<Id> PriorityItem<Id> {
    /// Creates a new [`PriorityItem`].
    #[must_use]
    pub fn new(id: Id, enabled: bool, title: impl Into<String>) -> Self {
        Self {
            id,
            enabled,
            title: title.into(),
            subtitle: None,
            badge: None,
        }
    }

    /// Sets an optional subtitle.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets an optional compact badge.
    #[must_use]
    pub fn badge(mut self, label: impl Into<String>, variant: BadgeVariant) -> Self {
        self.badge = Some((label.into(), variant));
        self
    }
}

/// Vertical reorderable list with enable togglers and up/down priority buttons.
pub struct PriorityList<'a, Id, Message> {
    items: Vec<PriorityItem<Id>>,
    on_toggle: Rc<dyn Fn(Id, bool) -> Message + 'a>,
    on_move_up: Box<dyn Fn(usize) -> Message + 'a>,
    on_move_down: Box<dyn Fn(usize) -> Message + 'a>,
    spacing: f32,
}

impl<'a, Id: Clone + 'a, Message: Clone + 'a> PriorityList<'a, Id, Message> {
    /// Creates a new [`PriorityList`].
    pub fn new(
        items: Vec<PriorityItem<Id>>,
        on_toggle: impl Fn(Id, bool) -> Message + 'a,
        on_move_up: impl Fn(usize) -> Message + 'a,
        on_move_down: impl Fn(usize) -> Message + 'a,
    ) -> Self {
        Self {
            items,
            on_toggle: Rc::new(on_toggle),
            on_move_up: Box::new(on_move_up),
            on_move_down: Box::new(on_move_down),
            spacing: 6.0,
        }
    }

    /// Sets vertical spacing between rows.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Renders this [`PriorityList`] into an [`Element`].
    pub fn view(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme> {
        let len = self.items.len();
        let locale = theme.locale();
        let accent = theme.accent().base;
        let muted_border = theme.neutral().border_subtle;

        let mut list_col = column![].spacing(self.spacing).width(Length::Fill);

        for (idx, item) in self.items.into_iter().enumerate() {
            let item_id = item.id.clone();
            let on_toggle_rc = Rc::clone(&self.on_toggle);

            let mut text_col = column![
                text(item.title)
                    .size(TextScale::Body.size())
                    .font(font_for(locale, iced::font::Weight::Semibold))
                    .class(if item.enabled {
                        TextClass::Primary
                    } else {
                        TextClass::Disabled
                    }),
            ]
            .spacing(2)
            .width(Length::Fill);

            if let Some(sub) = item.subtitle {
                text_col = text_col.push(
                    text(sub)
                        .size(TextScale::Caption.size())
                        .font(font_for(locale, TextScale::Caption.weight()))
                        .class(if item.enabled {
                            TextClass::Secondary
                        } else {
                            TextClass::Disabled
                        }),
                );
            }

            let rank = text(format!("#{}", idx + 1))
                .size(TextScale::Caption.size())
                .font(font_for(locale, iced::font::Weight::Semibold))
                .width(Length::Fixed(28.0))
                .class(if item.enabled {
                    TextClass::Accent
                } else {
                    TextClass::Muted
                });

            let mut up_btn = button(text("↑").size(14.0))
                .class(ButtonClass::CardAction)
                .padding(Padding::from([4, 9]));
            if idx > 0 {
                up_btn = up_btn.on_press((self.on_move_up)(idx));
            }

            let mut down_btn = button(text("↓").size(14.0))
                .class(ButtonClass::CardAction)
                .padding(Padding::from([4, 9]));
            if idx + 1 < len {
                down_btn = down_btn.on_press((self.on_move_down)(idx));
            }

            let mut row_el = row![
                rank,
                toggler(item.enabled)
                    .size(18.0)
                    .on_toggle(move |val| on_toggle_rc(item_id.clone(), val)),
                text_col,
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .padding(Padding {
                top: 10.0,
                right: 12.0,
                bottom: 10.0,
                left: 14.0 + ACCENT_STRIP_WIDTH,
            });

            if let Some((label, variant)) = item.badge {
                row_el = row_el.push(badge(theme, label, variant, BadgeStyle::Subtle));
            }

            row_el = row_el.push(up_btn).push(down_btn);

            let strip_color = if item.enabled { accent } else { muted_border };

            let entry = iced::widget::stack![
                container(row_el).width(Length::Fill),
                container(iced::widget::Space::new().width(0).height(0))
                    .width(ACCENT_STRIP_WIDTH)
                    .height(Length::Fill)
                    .class(ContainerClass::AccentStrip(strip_color)),
            ];

            list_col = list_col.push(
                container(entry)
                    .width(Length::Fill)
                    .class(ContainerClass::Card),
            );
        }

        list_col.into()
    }
}
