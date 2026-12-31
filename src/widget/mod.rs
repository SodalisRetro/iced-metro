//! Layer 2: Metro-exclusive composite and custom widgets.

pub mod animation;
pub mod badge;
pub mod card;
pub mod card_grid;
pub mod command_bar;
pub mod date_time;
pub mod dialog;
pub mod flyout;
pub mod info_bar;
pub mod nav_rail;
pub mod pivot;
pub mod priority_list;
pub mod progress_dots;
pub mod window_chrome;

pub use animation::{Transition, ease_out_cubic, ease_out_expo};
pub use badge::{BadgeStyle, BadgeVariant, badge};
pub use card::{MetroCard, SelectionIndicator, StripEdge};
pub use card_grid::{GridBreakpoints, columns_for_width, responsive_card_grid};
pub use command_bar::{CommandBar, CommandBarPlacement, CommandIcon, CommandItem};
pub use date_time::{DatePicker, MetroDate, MetroTime, TimePicker, days_in_month, is_leap_year};
pub use dialog::ContentDialog;
pub use flyout::Flyout;
pub use info_bar::InfoBar;
pub use nav_rail::{NavIndicatorStyle, NavItem, VerticalNavRail, rail_wordmark};
pub use pivot::{PivotBar, PivotTab};
pub use priority_list::{PriorityItem, PriorityList};
pub use progress_dots::{ProgressDots, ProgressDotsState, dot_position_and_alpha};
pub use window_chrome::{
    TitleBarClickTracker, WindowChrome, WindowChromeAction, handle_window_chrome_action,
    window_chrome_resize_frame,
};
