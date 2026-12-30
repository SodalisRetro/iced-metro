//! Neutral color palettes, semantic palettes, and strict Metro geometry tokens.

use iced::{Color, Shadow};

/// Global corner radius for Metro surfaces and controls (`0.0`, sharp right angles).
///
/// The only two exceptions specified by `iced-metro` are `CircleCommand` and `ProgressDots`.
pub const RADIUS_NONE: f32 = 0.0;

/// Thin structural divider and default card border width (`1.0px`).
pub const BORDER_SUBTLE: f32 = 1.0;

/// Interactive emphasis border width (`2.0px`).
pub const BORDER_INTERACTIVE: f32 = 2.0;

/// Accent strip width for `MetroCard`, `VerticalNavRail`, and `InfoBar` (`4.0px`).
pub const ACCENT_STRIP_WIDTH: f32 = 4.0;

/// Standard slim progress bar height (`4.0px`).
pub const PROGRESS_BAR_HEIGHT: f32 = 4.0;

/// Global flat shadow token (elevation disabled).
pub const SHADOW_NONE: Shadow = Shadow {
    color: Color::TRANSPARENT,
    offset: iced::Vector::ZERO,
    blur_radius: 0.0,
};

/// Semantic status roles defined by the Metro design system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Semantic {
    /// Completed, up-to-date, healthy.
    Success,
    /// Attention, update available, mismatch.
    Warning,
    /// Destructive action, error, validation failure.
    Danger,
    /// Neutral informational notice.
    Info,
    /// Elevated / administrator permission required (distinct from `Danger`).
    Elevated,
}

impl Semantic {
    /// All semantic variants in display order.
    pub const ALL: &'static [Self] = &[
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Elevated,
    ];
}

/// Neutral surface, border, and foreground colors for a resolved theme mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeutralPalette {
    /// Main content canvas background.
    pub canvas: Color,
    /// Left vertical navigation rail background.
    pub rail: Color,
    /// Cards, list rows, and resting input background.
    pub surface: Color,
    /// Hovered interactive card or row background.
    pub surface_hover: Color,
    /// Pressed interactive card or row background.
    pub surface_pressed: Color,
    /// Slide-out flyout, dropdown menu, and command bar background.
    pub flyout: Color,
    /// Subtle structural divider line.
    pub border_subtle: Color,
    /// Default card and resting control border.
    pub border_default: Color,
    /// Hovered or high-contrast control border.
    pub border_strong: Color,
    /// Primary headings and body text.
    pub text_primary: Color,
    /// Subtitles, metadata, and inactive nav labels.
    pub text_secondary: Color,
    /// Placeholders, helper notes, and timestamps.
    pub text_muted: Color,
    /// Disabled text and icons.
    pub text_disabled: Color,
    /// Backdrop scrim behind `Flyout` and `ContentDialog`.
    pub scrim: Color,
}

impl NeutralPalette {
    /// Dark mode neutral tokens.
    pub const DARK: Self = Self {
        canvas: rgb_hex(0x111111),
        rail: rgb_hex(0x181818),
        surface: rgb_hex(0x1F1F1F),
        surface_hover: rgb_hex(0x2A2A2A),
        surface_pressed: rgb_hex(0x323232),
        flyout: rgb_hex(0x1B1B1B),
        border_subtle: rgb_hex(0x2E2E2E),
        border_default: rgb_hex(0x454545),
        border_strong: rgb_hex(0x6E6E6E),
        text_primary: rgb_hex(0xFFFFFF),
        text_secondary: rgb_hex(0xB8B8B8),
        text_muted: rgb_hex(0x808080),
        text_disabled: rgb_hex(0x555555),
        scrim: Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.55,
        },
    };

    /// Light mode neutral tokens.
    pub const LIGHT: Self = Self {
        canvas: rgb_hex(0xF3F3F3),
        rail: rgb_hex(0xE9E9E9),
        surface: rgb_hex(0xFFFFFF),
        surface_hover: rgb_hex(0xF7F7F7),
        surface_pressed: rgb_hex(0xEDEDED),
        flyout: rgb_hex(0xFAFAFA),
        border_subtle: rgb_hex(0xE0E0E0),
        border_default: rgb_hex(0xC8C8C8),
        border_strong: rgb_hex(0x8A8A8A),
        text_primary: rgb_hex(0x111111),
        text_secondary: rgb_hex(0x555555),
        text_muted: rgb_hex(0x767676),
        text_disabled: rgb_hex(0xA6A6A6),
        scrim: Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.35,
        },
    };
}

/// Semantic color tokens for a resolved theme mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SemanticPalette {
    /// Success indicator color.
    pub success: Color,
    /// Warning indicator color.
    pub warning: Color,
    /// Danger / error indicator color.
    pub danger: Color,
    /// Info indicator color.
    pub info: Color,
    /// Elevated / UAC permission indicator color.
    pub elevated: Color,
}

impl SemanticPalette {
    /// Dark mode semantic tokens.
    pub const DARK: Self = Self {
        success: rgb_hex(0x16C60C),
        warning: rgb_hex(0xFFB900),
        danger: rgb_hex(0xE81123),
        info: rgb_hex(0x3A96DD),
        elevated: rgb_hex(0xF7630C),
    };

    /// Light mode semantic tokens.
    pub const LIGHT: Self = Self {
        success: rgb_hex(0x107C10),
        warning: rgb_hex(0x9A6700),
        danger: rgb_hex(0xC50F1F),
        info: rgb_hex(0x005A9E),
        elevated: rgb_hex(0xC24B08),
    };

    /// Returns the solid color for a [`Semantic`] role.
    #[must_use]
    pub const fn color(self, semantic: Semantic) -> Color {
        match semantic {
            Semantic::Success => self.success,
            Semantic::Warning => self.warning,
            Semantic::Danger => self.danger,
            Semantic::Info => self.info,
            Semantic::Elevated => self.elevated,
        }
    }

    /// Returns a subtle translucent tint (`alpha = 0.14`) for banners and badges.
    #[must_use]
    pub const fn subtle(self, semantic: Semantic) -> Color {
        let base = self.color(semantic);
        Color { a: 0.14, ..base }
    }

    /// Returns a high-contrast foreground color (`#FFFFFF` or `#111111`) for a filled semantic background.
    #[must_use]
    pub fn on_color(self, semantic: Semantic) -> Color {
        crate::theme::accent::contrasting_text_color(self.color(semantic))
    }
}

/// Converts a `0xRRGGBB` literal into an opaque sRGB [`Color`].
#[must_use]
pub const fn rgb_hex(hex: u32) -> Color {
    Color {
        r: ((hex >> 16) & 0xFF) as f32 / 255.0,
        g: ((hex >> 8) & 0xFF) as f32 / 255.0,
        b: (hex & 0xFF) as f32 / 255.0,
        a: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_tokens_match_spec() {
        assert_eq!(RADIUS_NONE, 0.0);
        assert_eq!(BORDER_SUBTLE, 1.0);
        assert_eq!(BORDER_INTERACTIVE, 2.0);
        assert_eq!(ACCENT_STRIP_WIDTH, 4.0);
        assert_eq!(PROGRESS_BAR_HEIGHT, 4.0);
        assert_eq!(SHADOW_NONE, Shadow::default());
    }
}
