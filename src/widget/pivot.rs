//! Secondary large-typography horizontal tab bar (`PivotBar`).

use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length, Padding};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::style::scrollable::ScrollableClass;
use crate::theme::{MetroTheme, TextScale, font_for};

/// Single tab entry inside a [`PivotBar`].
#[derive(Debug, Clone)]
pub struct PivotTab<Id> {
    /// Identifier emitted when clicked.
    pub id: Id,
    /// Display label.
    pub label: String,
    /// Optional trailing count shown in muted caption style.
    pub count: Option<usize>,
}

impl<Id> PivotTab<Id> {
    /// Creates a new pivot tab.
    #[must_use]
    pub fn new(id: Id, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            count: None,
        }
    }

    /// Adds an optional item count next to the label.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
}

/// Win8-inspired large horizontal pivot tab switcher.
pub struct PivotBar<'a, Id, Message> {
    tabs: Vec<PivotTab<Id>>,
    active_id: Id,
    show_underline: bool,
    spacing: f32,
    on_select: Box<dyn Fn(Id) -> Message + 'a>,
}

impl<'a, Id: Clone + PartialEq + 'a, Message: Clone + 'a> PivotBar<'a, Id, Message> {
    /// Creates a new [`PivotBar`].
    pub fn new(
        tabs: Vec<PivotTab<Id>>,
        active_id: Id,
        on_select: impl Fn(Id) -> Message + 'a,
    ) -> Self {
        Self {
            tabs,
            active_id,
            show_underline: true,
            spacing: 24.0,
            on_select: Box::new(on_select),
        }
    }

    /// Toggles the `2px` accent underline beneath the active tab.
    #[must_use]
    pub fn show_underline(mut self, show: bool) -> Self {
        self.show_underline = show;
        self
    }

    /// Sets horizontal spacing between pivot tabs.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Renders the [`PivotBar`] into an [`Element`].
    pub fn view(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme> {
        let locale = theme.locale();
        let accent = theme.accent().base;
        let pivot_scale = TextScale::Pivot;
        let caption_scale = TextScale::Caption;

        let mut tab_row = row![].spacing(self.spacing).align_y(Alignment::End);

        for tab in self.tabs {
            let active = tab.id == self.active_id;

            let mut label_row = row![
                text(tab.label)
                    .size(pivot_scale.size())
                    .font(font_for(
                        locale,
                        if active {
                            iced::font::Weight::Normal
                        } else {
                            iced::font::Weight::Light
                        },
                    ))
                    .line_height(iced::widget::text::LineHeight::Relative(
                        pivot_scale.line_height()
                    )),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            if let Some(count) = tab.count {
                label_row = label_row.push(
                    text(count.to_string())
                        .size(caption_scale.size())
                        .font(font_for(locale, caption_scale.weight()))
                        .class(if active {
                            TextClass::Accent
                        } else {
                            TextClass::Muted
                        }),
                );
            }

            let btn = button(label_row)
                .class(ButtonClass::PivotTab { active })
                .padding(Padding {
                    top: 2.0,
                    right: 2.0,
                    bottom: 6.0,
                    left: 0.0,
                })
                .on_press((self.on_select)(tab.id));

            let indicator = if self.show_underline && active {
                container(Space::new().width(0).height(0))
                    .width(Length::Fill)
                    .height(2.0)
                    .class(ContainerClass::AccentStrip(accent))
            } else {
                container(Space::new().width(0).height(2.0))
            };

            tab_row = tab_row.push(column![btn, indicator].width(Length::Shrink));
        }

        scrollable(tab_row)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(2).scroller_width(2),
            ))
            .class(ScrollableClass::Minimal)
            .into()
    }
}
