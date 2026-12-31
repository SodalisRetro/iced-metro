//! Windows 8 Modern UI / Metro design system and widget library for **`iced 0.14`**.
//!
//! # Architecture
//! - [`theme`]: Design tokens, Dark/Light palettes, semantic colors, accent presets, WCAG contrast
//!   helpers, typography scale, locale-ordered CJK font fallbacks, and [`MetroTheme`].
//! - [`style`]: Layer 1 `iced 0.14` `Catalog` implementations and strongly typed `Class` enums.
//! - [`widget`]: Layer 2 composite and custom Metro widgets (`VerticalNavRail`, `PivotBar`,
//!   `MetroCard`, `ResponsiveCardGrid`, `ProgressDots`, `Flyout`, `ContentDialog`, `CommandBar`,
//!   `InfoBar`, `PriorityList`, `Badge`, `DatePicker`, `TimePicker`, and optional `WindowChrome`).
//! - [`platform`]: Optional Windows system theme and DWM accent color detection.

pub mod platform;
pub mod style;
pub mod theme;
pub mod widget;

pub use theme::{
    ACCENT_STRIP_WIDTH, AccentPalette, AccentSource, BORDER_INTERACTIVE, BORDER_SUBTLE, Locale,
    MetroAccent, MetroTheme, NeutralPalette, PRIMARY_FONT_FAMILY, PROGRESS_BAR_HEIGHT, RADIUS_NONE,
    ResolvedMode, SHADOW_NONE, Semantic, SemanticPalette, TextScale, ThemeMode, contrast_ratio,
    contrasting_text_color, font_fallbacks, font_for, mix_color, relative_luminance, rgb_hex,
};
