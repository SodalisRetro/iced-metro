//! Optional frameless custom Metro window title bar (`WindowChrome`).
//!
//! By default, host apps are recommended to use native OS window decorations
//! (to preserve Windows 11 Snap Layouts). Use `WindowChrome` when offering an
//! optional frameless Metro header mode (`window::Settings { decorations: false, .. }`).

use std::time::{Duration, Instant};

use iced::mouse::Interaction;
use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::window::{self, Direction, Id};
use iced::{Alignment, Element, Length, Padding, Task};

use crate::style::TextClass;
use crate::style::button::ButtonClass;
use crate::style::container::ContainerClass;
use crate::theme::{MetroTheme, TextScale, font_for};

/// Actions emitted by [`WindowChrome`] and [`window_chrome_resize_frame`].
#[derive(Debug, Clone, Copy)]
pub enum WindowChromeAction {
    /// Start dragging the window with the primary mouse button.
    StartDrag,
    /// Minimize the window.
    Minimize,
    /// Toggle maximized/restored state.
    ToggleMaximize,
    /// Close the window.
    Close,
    /// Begin interactive window resize along `direction`.
    Resize(Direction),
}

/// Maps a [`WindowChromeAction`] directly to an `iced::window` [`Task`].
pub fn handle_window_chrome_action<Message>(id: Id, action: WindowChromeAction) -> Task<Message> {
    match action {
        WindowChromeAction::StartDrag => window::drag(id),
        WindowChromeAction::Minimize => window::minimize(id, true),
        WindowChromeAction::ToggleMaximize => window::toggle_maximize(id),
        WindowChromeAction::Close => window::close(id),
        WindowChromeAction::Resize(dir) => window::drag_resize(id, dir),
    }
}

/// Helper to detect double-clicks on the custom title bar drag strip.
#[derive(Debug, Clone, Default)]
pub struct TitleBarClickTracker {
    last_click: Option<Instant>,
}

impl TitleBarClickTracker {
    /// Registers a press and returns `true` if it qualifies as a double-click (`<= 380ms`).
    pub fn register_press(&mut self, now: Instant) -> bool {
        let is_double = self
            .last_click
            .is_some_and(|prev| now.saturating_duration_since(prev) <= Duration::from_millis(380));
        self.last_click = if is_double { None } else { Some(now) };
        is_double
    }
}

/// Optional frameless Metro window title bar (`34px` height by default).
pub struct WindowChrome<'a, Message> {
    enabled: bool,
    height: f32,
    title: String,
    leading: Option<Element<'a, Message, MetroTheme>>,
    show_minimize: bool,
    show_maximize: bool,
    show_close: bool,
    on_action: Box<dyn Fn(WindowChromeAction) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> WindowChrome<'a, Message> {
    /// Creates a new [`WindowChrome`] bar.
    pub fn new(
        enabled: bool,
        title: impl Into<String>,
        on_action: impl Fn(WindowChromeAction) -> Message + 'a,
    ) -> Self {
        Self {
            enabled,
            height: 34.0,
            title: title.into(),
            leading: None,
            show_minimize: true,
            show_maximize: true,
            show_close: true,
            on_action: Box::new(on_action),
        }
    }

    /// Sets the bar height (spec recommends `32.0–36.0`, default `34.0`).
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Sets an optional leading element (e.g. app icon or back button).
    #[must_use]
    pub fn leading(mut self, leading: impl Into<Element<'a, Message, MetroTheme>>) -> Self {
        self.leading = Some(leading.into());
        self
    }

    /// Shows or hides the minimize button.
    #[must_use]
    pub fn show_minimize(mut self, show: bool) -> Self {
        self.show_minimize = show;
        self
    }

    /// Shows or hides the maximize/restore button.
    #[must_use]
    pub fn show_maximize(mut self, show: bool) -> Self {
        self.show_maximize = show;
        self
    }

    /// Shows or hides the close button.
    #[must_use]
    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Renders the chrome bar when `enabled`, or an empty zero-height element when disabled.
    pub fn view(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme> {
        if !self.enabled {
            return Space::new().width(0).height(0).into();
        }

        let locale = theme.locale();
        let caption = TextScale::Caption;

        let mut drag_row = row![].spacing(8).align_y(Alignment::Center);
        if let Some(leading) = self.leading {
            drag_row = drag_row.push(leading);
        }
        drag_row = drag_row.push(
            text(self.title)
                .size(caption.size())
                .font(font_for(locale, iced::font::Weight::Normal))
                .class(TextClass::Secondary),
        );
        drag_row = drag_row.push(iced::widget::space::horizontal());

        let drag_area = mouse_area(
            container(drag_row)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(Padding::from([0, 12]))
                .align_y(iced::alignment::Vertical::Center),
        )
        .on_press((self.on_action)(WindowChromeAction::StartDrag))
        .on_double_click((self.on_action)(WindowChromeAction::ToggleMaximize));

        let mut bar = row![drag_area]
            .height(Length::Fixed(self.height))
            .width(Length::Fill)
            .align_y(Alignment::Center);

        let control_btn = |glyph: &'static str, is_close: bool, action: WindowChromeAction| {
            button(
                container(text(glyph).size(13.0).line_height(1.0))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .class(ButtonClass::WindowControl { is_close })
            .width(46.0)
            .height(Length::Fixed(self.height))
            .padding(0)
            .on_press((self.on_action)(action))
        };

        if self.show_minimize {
            bar = bar.push(control_btn("—", false, WindowChromeAction::Minimize));
        }
        if self.show_maximize {
            bar = bar.push(control_btn("□", false, WindowChromeAction::ToggleMaximize));
        }
        if self.show_close {
            bar = bar.push(control_btn("×", true, WindowChromeAction::Close));
        }

        column![
            container(bar)
                .width(Length::Fill)
                .height(Length::Fixed(self.height))
                .class(ContainerClass::WindowChrome),
            container(Space::new().width(0).height(0))
                .width(Length::Fill)
                .height(1.0)
                .class(ContainerClass::CustomBg(theme.neutral().border_subtle)),
        ]
        .into()
    }
}

/// Wraps `content` with 8-direction invisible edge/corner resize handles when `enabled == true`.
///
/// Recommended for frameless windows so users can resize from any edge or corner.
pub fn window_chrome_resize_frame<'a, Message: Clone + 'a>(
    enabled: bool,
    content: impl Into<Element<'a, Message, MetroTheme>>,
    on_action: impl Fn(WindowChromeAction) -> Message + 'a,
) -> Element<'a, Message, MetroTheme> {
    let content_el = content.into();
    if !enabled {
        return content_el;
    }

    const EDGE: f32 = 4.0;
    let handle = |w: Length, h: Length, dir: Direction, cursor: Interaction| {
        mouse_area(Space::new().width(w).height(h))
            .on_press(on_action(WindowChromeAction::Resize(dir)))
            .interaction(cursor)
    };

    let top_row = row![
        handle(Length::Fixed(EDGE * 2.0), Length::Fixed(EDGE), Direction::NorthWest, Interaction::ResizingDiagonallyDown),
        handle(Length::Fill, Length::Fixed(EDGE), Direction::North, Interaction::ResizingVertically),
        handle(Length::Fixed(EDGE * 2.0), Length::Fixed(EDGE), Direction::NorthEast, Interaction::ResizingDiagonallyUp),
    ];

    let mid_row = row![
        handle(Length::Fixed(EDGE), Length::Fill, Direction::West, Interaction::ResizingHorizontally),
        container(content_el).width(Length::Fill).height(Length::Fill),
        handle(Length::Fixed(EDGE), Length::Fill, Direction::East, Interaction::ResizingHorizontally),
    ]
    .height(Length::Fill);

    let bottom_row = row![
        handle(Length::Fixed(EDGE * 2.0), Length::Fixed(EDGE), Direction::SouthWest, Interaction::ResizingDiagonallyUp),
        handle(Length::Fill, Length::Fixed(EDGE), Direction::South, Interaction::ResizingVertically),
        handle(Length::Fixed(EDGE * 2.0), Length::Fixed(EDGE), Direction::SouthEast, Interaction::ResizingDiagonallyDown),
    ];

    column![top_row, mid_row, bottom_row]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
