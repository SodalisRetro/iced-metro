//! Theme modes, accent presets, accent derivation, and WCAG contrast helpers.

use std::fmt;

use iced::Color;

use super::palette::rgb_hex;

/// Requested theme appearance mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeMode {
    /// Force light neutral surfaces.
    Light,
    /// Force dark neutral surfaces.
    #[default]
    Dark,
    /// Follow the operating system preference when `system-theme` is enabled.
    System,
}

impl fmt::Display for ThemeMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Light => f.write_str("Light"),
            Self::Dark => f.write_str("Dark"),
            Self::System => f.write_str("System"),
        }
    }
}

/// Concrete light/dark mode after resolving [`ThemeMode::System`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolvedMode {
    /// Light neutral surfaces.
    Light,
    /// Dark neutral surfaces.
    Dark,
}

impl ResolvedMode {
    /// Returns `true` when this mode is dark.
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

/// Built-in Metro accent color presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MetroAccent {
    /// Classic Metro orange (`#DA532C`). Default recommendation.
    #[default]
    BlazeOrange,
    /// Classic Windows blue (`#0078D7`).
    Cobalt,
    /// Teal (`#008299`).
    Teal,
    /// Emerald green (`#00A300`).
    Emerald,
    /// Crimson red (`#E51400`).
    Crimson,
    /// Magenta (`#FF0097`).
    Magenta,
    /// Violet (`#603CBA`).
    Violet,
    /// Steel blue-gray (`#647687`).
    Steel,
}

impl MetroAccent {
    /// All built-in accent presets in spec order.
    pub const ALL: &'static [Self] = &[
        Self::BlazeOrange,
        Self::Cobalt,
        Self::Teal,
        Self::Emerald,
        Self::Crimson,
        Self::Magenta,
        Self::Violet,
        Self::Steel,
    ];

    /// Returns the base sRGB color of this preset.
    #[must_use]
    pub const fn color(self) -> Color {
        match self {
            Self::BlazeOrange => rgb_hex(0xDA532C),
            Self::Cobalt => rgb_hex(0x0078D7),
            Self::Teal => rgb_hex(0x008299),
            Self::Emerald => rgb_hex(0x00A300),
            Self::Crimson => rgb_hex(0xE51400),
            Self::Magenta => rgb_hex(0xFF0097),
            Self::Violet => rgb_hex(0x603CBA),
            Self::Steel => rgb_hex(0x647687),
        }
    }

    /// Returns the display name of this preset.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BlazeOrange => "Blaze Orange",
            Self::Cobalt => "Cobalt",
            Self::Teal => "Teal",
            Self::Emerald => "Emerald",
            Self::Crimson => "Crimson",
            Self::Magenta => "Magenta",
            Self::Violet => "Violet",
            Self::Steel => "Steel",
        }
    }
}

impl fmt::Display for MetroAccent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Source used to determine the active theme accent color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AccentSource {
    /// Follow the operating system accent color (falls back to [`MetroAccent::BlazeOrange`]).
    System,
    /// Use one of the built-in [`MetroAccent`] presets.
    Preset(MetroAccent),
    /// Use an arbitrary user-supplied [`Color`].
    Custom(Color),
}

impl Default for AccentSource {
    fn default() -> Self {
        Self::Preset(MetroAccent::BlazeOrange)
    }
}

/// Derived accent palette computed dynamically from a base color and resolved mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccentPalette {
    /// Base accent color.
    pub base: Color,
    /// Hover state accent color (lighter in Dark mode, darker in Light mode).
    pub hover: Color,
    /// Pressed state accent color (darkened in both modes).
    pub pressed: Color,
    /// Low-opacity accent tint (`alpha = 0.16`) for subtle highlights and selection backgrounds.
    pub subtle: Color,
    /// WCAG-adaptive foreground text/icon color (`#FFFFFF` or `#111111`) for use on `base`.
    pub on_accent: Color,
}

impl AccentPalette {
    /// Derives a full [`AccentPalette`] from a base color and theme mode.
    #[must_use]
    pub fn derive(base: Color, mode: ResolvedMode) -> Self {
        let base = Color { a: 1.0, ..base };
        let hover = match mode {
            ResolvedMode::Dark => mix_color(base, Color::WHITE, 0.12),
            ResolvedMode::Light => mix_color(base, Color::BLACK, 0.10),
        };
        let pressed = mix_color(base, Color::BLACK, 0.18);
        let subtle = Color { a: 0.16, ..base };
        let on_accent = contrasting_text_color(base);

        Self {
            base,
            hover,
            pressed,
            subtle,
            on_accent,
        }
    }
}

/// Linearly interpolates between two sRGB colors (`t = 0.0` yields `a`, `t = 1.0` yields `b`).
#[must_use]
pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn srgb_to_linear(channel: f32) -> f32 {
    let c = channel.clamp(0.0, 1.0);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes the WCAG 2.1 relative luminance of an sRGB color in `[0.0, 1.0]`.
#[must_use]
pub fn relative_luminance(color: Color) -> f32 {
    let r = srgb_to_linear(color.r);
    let g = srgb_to_linear(color.g);
    let b = srgb_to_linear(color.b);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Computes the WCAG 2.1 contrast ratio between two colors in `[1.0, 21.0]`.
#[must_use]
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Picks either `#FFFFFF` or `#111111`, whichever has higher WCAG contrast against `background`.
#[must_use]
pub fn contrasting_text_color(background: Color) -> Color {
    const LIGHT_TEXT: Color = rgb_hex(0xFFFFFF);
    const DARK_TEXT: Color = rgb_hex(0x111111);

    let on_light = contrast_ratio(background, LIGHT_TEXT);
    let on_dark = contrast_ratio(background, DARK_TEXT);

    if on_light >= on_dark {
        LIGHT_TEXT
    } else {
        DARK_TEXT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_ratio_black_white() {
        let ratio = contrast_ratio(Color::WHITE, Color::BLACK);
        assert!((ratio - 21.0).abs() < 0.01);
    }

    #[test]
    fn on_accent_readable_for_all_presets_and_extremes() {
        let dark_text = rgb_hex(0x111111);
        let light_text = rgb_hex(0xFFFFFF);

        for preset in MetroAccent::ALL {
            let color = preset.color();
            let fg = contrasting_text_color(color);
            assert!(fg == dark_text || fg == light_text);
            assert!(
                contrast_ratio(color, fg) >= 3.0,
                "preset {} had insufficient contrast {}",
                preset.name(),
                contrast_ratio(color, fg)
            );
        }

        // Pure white, yellow, and lime must choose dark text.
        assert_eq!(contrasting_text_color(Color::WHITE), dark_text);
        assert_eq!(contrasting_text_color(rgb_hex(0xFFFF00)), dark_text);
        assert_eq!(contrasting_text_color(rgb_hex(0x00FF00)), dark_text);

        // Pure black and near-black must choose white text.
        assert_eq!(contrasting_text_color(Color::BLACK), light_text);
        assert_eq!(contrasting_text_color(rgb_hex(0x111111)), light_text);
    }

    #[test]
    fn accent_derivation_shifts_correctly_per_mode() {
        let base = MetroAccent::Cobalt.color();
        let dark = AccentPalette::derive(base, ResolvedMode::Dark);
        let light = AccentPalette::derive(base, ResolvedMode::Light);

        assert!(relative_luminance(dark.hover) > relative_luminance(dark.base));
        assert!(relative_luminance(light.hover) < relative_luminance(light.base));
        assert!(relative_luminance(dark.pressed) < relative_luminance(dark.base));
        assert!(relative_luminance(light.pressed) < relative_luminance(light.base));
        assert!((dark.subtle.a - 0.16).abs() < f32::EPSILON);
        assert_eq!(dark.on_accent, contrasting_text_color(base));
    }
}
