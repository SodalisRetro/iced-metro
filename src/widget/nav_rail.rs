//! Left vertical functional navigation rail (`VerticalNavRail`).

use iced::widget::{Space, button, column, container, row, stack, text};
use iced::{Alignment, Element, Length, Padding};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::style::rule;
use crate::theme::{ACCENT_STRIP_WIDTH, MetroTheme, TextScale, font_for};
use crate::widget::badge::{BadgeStyle, BadgeVariant, badge};

/// Active item visual indicator style for [`VerticalNavRail`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavIndicatorStyle {
    /// Subtle accent tint background with a `4px` left accent bar.
    #[default]
    LeftBar,
    /// Solid accent color fill across the active row.
    FullFill,
}

/// Navigation entry descriptor for [`VerticalNavRail`].
#[derive(Debug, Clone)]
pub struct NavItem<Id> {
    /// Unique identifier returned when selected.
    pub id: Id,
    /// Display label.
    pub label: String,
    /// Optional short glyph/icon text rendered before the label.
    pub icon: Option<String>,
    /// Optional numeric count badge rendered on the trailing edge.
    pub count: Option<usize>,
}

impl<Id> NavItem<Id> {
    /// Creates a new navigation item with an identifier and label.
    #[must_use]
    pub fn new(id: Id, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            icon: None,
            count: None,
        }
    }

    /// Sets an optional leading icon string.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets an optional trailing count badge.
    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
}

/// Left vertical navigation rail builder.
pub struct VerticalNavRail<'a, Id, Message> {
    width: f32,
    header: Option<Element<'a, Message, MetroTheme>>,
    items: Vec<NavItem<Id>>,
    bottom_items: Vec<NavItem<Id>>,
    active_id: Id,
    indicator_style: NavIndicatorStyle,
    on_select: Box<dyn Fn(Id) -> Message + 'a>,
}

impl<'a, Id: Clone + PartialEq + 'a, Message: Clone + 'a> VerticalNavRail<'a, Id, Message> {
    /// Creates a new [`VerticalNavRail`].
    pub fn new(
        items: Vec<NavItem<Id>>,
        active_id: Id,
        on_select: impl Fn(Id) -> Message + 'a,
    ) -> Self {
        Self {
            width: 212.0,
            header: None,
            items,
            bottom_items: Vec::new(),
            active_id,
            indicator_style: NavIndicatorStyle::default(),
            on_select: Box::new(on_select),
        }
    }

    /// Sets the fixed rail width (spec recommends `200.0–220.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets an optional header slot (e.g. application wordmark).
    #[must_use]
    pub fn header(mut self, header: impl Into<Element<'a, Message, MetroTheme>>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets bottom-pinned navigation items (e.g. settings, about).
    #[must_use]
    pub fn bottom_items(mut self, items: Vec<NavItem<Id>>) -> Self {
        self.bottom_items = items;
        self
    }

    /// Sets the active item indicator style.
    #[must_use]
    pub fn indicator_style(mut self, style: NavIndicatorStyle) -> Self {
        self.indicator_style = style;
        self
    }

    /// Renders this navigation rail into an [`Element`].
    pub fn view(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme> {
        let full_fill = matches!(self.indicator_style, NavIndicatorStyle::FullFill);
        let locale = theme.locale();
        let accent_color = theme.accent().base;

        let build_item = |item: NavItem<Id>, on_select: &dyn Fn(Id) -> Message| -> Element<'a, Message, MetroTheme> {
            let active = item.id == self.active_id;
            let body_scale = TextScale::Body;

            let mut r = row![].spacing(10).align_y(Alignment::Center);
            if let Some(icon) = item.icon {
                r = r.push(
                    text(icon)
                        .size(14.0)
                        .width(Length::Fixed(18.0))
                        .align_x(iced::alignment::Horizontal::Center),
                );
            }

            r = r.push(
                text(item.label)
                    .size(body_scale.size())
                    .font(font_for(
                        locale,
                        if active {
                            iced::font::Weight::Semibold
                        } else {
                            body_scale.weight()
                        },
                    ))
                    .width(Length::Fill),
            );

            if let Some(count) = item.count {
                let b = if active && full_fill {
                    badge(
                        theme,
                        count.to_string(),
                        BadgeVariant::Custom(theme.accent().on_accent),
                        BadgeStyle::Subtle,
                    )
                } else {
                    badge(
                        theme,
                        count.to_string(),
                        if active {
                            BadgeVariant::Accent
                        } else {
                            BadgeVariant::Neutral
                        },
                        BadgeStyle::Filled,
                    )
                };
                r = r.push(b);
            }

            let btn = button(r)
                .class(ButtonClass::NavTab { active, full_fill })
                .width(Length::Fill)
                .padding(Padding::from([11, 16]))
                .on_press(on_select(item.id));

            if active && !full_fill {
                stack![
                    btn,
                    container(Space::new().width(0).height(0))
                        .width(ACCENT_STRIP_WIDTH)
                        .height(Length::Fill)
                        .class(ContainerClass::AccentStrip(accent_color)),
                ]
                .into()
            } else {
                btn.into()
            }
        };

        let mut rail_col = column![].width(Length::Fill).height(Length::Fill);

        if let Some(header) = self.header {
            rail_col = rail_col.push(
                container(header)
                    .width(Length::Fill)
                    .padding(Padding {
                        top: 22.0,
                        right: 16.0,
                        bottom: 18.0,
                        left: 16.0,
                    }),
            );
        }

        for item in self.items {
            rail_col = rail_col.push(build_item(item, self.on_select.as_ref()));
        }

        rail_col = rail_col.push(iced::widget::space::vertical());

        if !self.bottom_items.is_empty() {
            rail_col = rail_col.push(
                container(rule::divider_h())
                    .padding(Padding::from([0, 12]))
                    .width(Length::Fill),
            );
            rail_col = rail_col.push(Space::new().height(6));
            for item in self.bottom_items {
                rail_col = rail_col.push(build_item(item, self.on_select.as_ref()));
            }
            rail_col = rail_col.push(Space::new().height(8));
        }

        let rail = container(rail_col)
            .width(self.width)
            .height(Length::Fill)
            .class(ContainerClass::Rail);

        row![
            rail,
            container(Space::new().width(0).height(0))
                .width(1.0)
                .height(Length::Fill)
                .class(ContainerClass::CustomBg(theme.neutral().border_subtle)),
        ]
        .height(Length::Fill)
        .into()
    }
}

/// Convenience constructor to keep `TextClass` reachable for rail headers.
#[must_use]
pub fn rail_wordmark<'a>(theme: &MetroTheme, title: impl Into<String>) -> Element<'a, (), MetroTheme> {
    text(title.into())
        .size(TextScale::SectionTitle.size())
        .font(font_for(theme.locale(), iced::font::Weight::Bold))
        .class(TextClass::Primary)
        .into()
}
