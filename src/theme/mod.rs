//! Core [`MetroTheme`] definition and `iced::theme::Base` implementation.

pub mod accent;
pub mod palette;
pub mod typography;

use iced::theme::{self, Base, Mode};
use iced::Color;

use crate::platform::detect_system_theme;

pub use accent::{
    AccentPalette, AccentSource, MetroAccent, ThemeMode, contrast_ratio, contrasting_text_color,
    mix_color, relative_luminance,
};
pub use palette::{
    ACCENT_STRIP_WIDTH, BORDER_INTERACTIVE, BORDER_SUBTLE, NeutralPalette, PROGRESS_BAR_HEIGHT,
    RADIUS_NONE, SHADOW_NONE, Semantic, SemanticPalette, rgb_hex,
};
pub use typography::{Locale, PRIMARY_FONT_FAMILY, TextScale, font_fallbacks, font_for};

/// Complete Metro theme configuration implementing `iced 0.14` `Base` and widget `Catalog` traits.
#[derive(Debug, Clone, PartialEq)]
pub struct MetroTheme {
    mode: ThemeMode,
    resolved_mode: ResolvedMode,
    accent_source: AccentSource,
    locale: Locale,
    neutral: NeutralPalette,
    semantic: SemanticPalette,
    accent: AccentPalette,
    id: String,
}

impl Default for MetroTheme {
    fn default() -> Self {
        Self::dark(AccentSource::default())
    }
}

impl MetroTheme {
    /// Creates a new [`MetroTheme`] from the requested mode and accent source.
    #[must_use]
    pub fn new(mode: ThemeMode, accent_source: AccentSource) -> Self {
        Self::build(mode, accent_source, Locale::default())
    }

    /// Creates a dark [`MetroTheme`] with the given accent source.
    #[must_use]
    pub fn dark(accent_source: AccentSource) -> Self {
        Self::build(ThemeMode::Dark, accent_source, Locale::default())
    }

    /// Creates a light [`MetroTheme`] with the given accent source.
    #[must_use]
    pub fn light(accent_source: AccentSource) -> Self {
        Self::build(ThemeMode::Light, accent_source, Locale::default())
    }

    /// Creates a [`MetroTheme`] following the system theme mode and accent color.
    #[must_use]
    pub fn system() -> Self {
        Self::build(ThemeMode::System, AccentSource::System, Locale::default())
    }

    /// Returns a copy of this theme with a new [`ThemeMode`].
    #[must_use]
    pub fn with_mode(&self, mode: ThemeMode) -> Self {
        Self::build(mode, self.accent_source, self.locale)
    }

    /// Returns a copy of this theme with a new [`AccentSource`].
    #[must_use]
    pub fn with_accent(&self, accent_source: AccentSource) -> Self {
        Self::build(self.mode, accent_source, self.locale)
    }

    /// Returns a copy of this theme with a new [`Locale`].
    #[must_use]
    pub fn with_locale(&self, locale: Locale) -> Self {
        Self::build(self.mode, self.accent_source, locale)
    }

    fn build(mode: ThemeMode, accent_source: AccentSource, locale: Locale) -> Self {
        let needs_system =
            matches!(mode, ThemeMode::System) || matches!(accent_source, AccentSource::System);
        let sys = if needs_system {
            Some(detect_system_theme())
        } else {
            None
        };

        let resolved_mode = match mode {
            ThemeMode::Light => ResolvedMode::Light,
            ThemeMode::Dark => ResolvedMode::Dark,
            ThemeMode::System => sys.map_or(ResolvedMode::Dark, |s| s.mode),
        };

        let base_accent = match accent_source {
            AccentSource::System => sys
                .and_then(|s| s.accent)
                .unwrap_or_else(|| MetroAccent::BlazeOrange.color()),
            AccentSource::Preset(preset) => preset.color(),
            AccentSource::Custom(color) => color,
        };

        let (neutral, semantic) = match resolved_mode {
            ResolvedMode::Dark => (NeutralPalette::DARK, SemanticPalette::DARK),
            ResolvedMode::Light => (NeutralPalette::LIGHT, SemanticPalette::LIGHT),
        };

        let accent = AccentPalette::derive(base_accent, resolved_mode);
        let id = format!(
            "metro-{}-{:02x}{:02x}{:02x}-{}",
            match resolved_mode {
                ResolvedMode::Dark => "dark",
                ResolvedMode::Light => "light",
            },
            (accent.base.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (accent.base.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (accent.base.b.clamp(0.0, 1.0) * 255.0).round() as u8,
            locale.tag()
        );

        Self {
            mode,
            resolved_mode,
            accent_source,
            locale,
            neutral,
            semantic,
            accent,
            id,
        }
    }

    /// Returns the neutral surface and text palette.
    #[must_use]
    pub const fn neutral(&self) -> &NeutralPalette {
        &self.neutral
    }

    /// Returns the semantic color palette.
    #[must_use]
    pub const fn semantic(&self) -> &SemanticPalette {
        &self.semantic
    }

    /// Returns the derived accent palette.
    #[must_use]
    pub const fn accent(&self) -> &AccentPalette {
        &self.accent
    }

    /// Returns the requested [`ThemeMode`].
    #[must_use]
    pub const fn mode(&self) -> ThemeMode {
        self.mode
    }

    /// Returns the concrete [`ResolvedMode`].
    #[must_use]
    pub const fn resolved_mode(&self) -> ResolvedMode {
        self.resolved_mode
    }

    /// Returns the configured [`AccentSource`].
    #[must_use]
    pub const fn accent_source(&self) -> AccentSource {
        self.accent_source
    }

    /// Returns the configured [`Locale`].
    #[must_use]
    pub const fn locale(&self) -> Locale {
        self.locale
    }

    /// Returns `true` when the resolved mode is dark.
    #[must_use]
    pub const fn is_dark(&self) -> bool {
        self.resolved_mode.is_dark()
    }

    /// Returns a stable unique identifier string for the current resolved theme configuration.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Converts the theme tokens into an `iced::theme::Palette`.
    #[must_use]
    pub const fn to_iced_palette(&self) -> iced::theme::Palette {
        iced::theme::Palette {
            background: self.neutral.canvas,
            text: self.neutral.text_primary,
            primary: self.accent.base,
            success: self.semantic.success,
            warning: self.semantic.warning,
            danger: self.semantic.danger,
        }
    }

    /// Returns the color for a given [`Semantic`] role.
    #[must_use]
    pub const fn semantic_color(&self, semantic: Semantic) -> Color {
        self.semantic.color(semantic)
    }
}

impl Base for MetroTheme {
    fn default(preference: Mode) -> Self {
        match preference {
            Mode::Light => Self::light(AccentSource::default()),
            Mode::Dark | Mode::None => Self::dark(AccentSource::default()),
        }
    }

    fn mode(&self) -> Mode {
        match self.resolved_mode {
            ResolvedMode::Light => Mode::Light,
            ResolvedMode::Dark => Mode::Dark,
        }
    }

    fn base(&self) -> theme::Style {
        theme::Style {
            background_color: self.neutral.canvas,
            text_color: self.neutral.text_primary,
        }
    }

    fn palette(&self) -> Option<iced::theme::Palette> {
        Some(self.to_iced_palette())
    }

    fn name(&self) -> &str {
        &self.id
    }
}

pub use accent::ResolvedMode;
