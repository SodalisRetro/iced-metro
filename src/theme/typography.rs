//! Typography scale and locale-ordered CJK font fallback helpers.
//!
//! This crate intentionally does NOT bundle static CJK font files. It relies on
//! system fonts (e.g. `Segoe UI` + locale-ordered CJK fallbacks on Windows).

use std::fmt;

use iced::font::{Family, Weight};
use iced::widget::text::{LineHeight, Text};
use iced::widget::text;
use iced::Font;

use super::MetroTheme;

/// Supported UI locales for CJK glyph preference ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Locale {
    /// English (United States).
    EnUs,
    /// Simplified Chinese (Mainland China).
    #[default]
    ZhCn,
    /// Traditional Chinese (Taiwan).
    ZhTw,
    /// Traditional Chinese (Hong Kong).
    ZhHk,
    /// Japanese (Japan).
    JaJp,
    /// Korean (South Korea).
    KoKr,
    /// Russian (Russia).
    RuRu,
}

impl Locale {
    /// All locales supported by the font fallback helper.
    pub const ALL: &'static [Self] = &[
        Self::ZhCn,
        Self::ZhTw,
        Self::ZhHk,
        Self::JaJp,
        Self::KoKr,
        Self::EnUs,
        Self::RuRu,
    ];

    /// Parses a BCP-47 language tag (case-insensitive), falling back to [`Locale::EnUs`].
    #[must_use]
    pub fn from_tag(tag: &str) -> Self {
        let lower = tag.trim().to_ascii_lowercase();
        if lower.starts_with("zh-tw") || lower.starts_with("zh-hant-tw") {
            Self::ZhTw
        } else if lower.starts_with("zh-hk") || lower.starts_with("zh-mo") {
            Self::ZhHk
        } else if lower.starts_with("zh") {
            Self::ZhCn
        } else if lower.starts_with("ja") {
            Self::JaJp
        } else if lower.starts_with("ko") {
            Self::KoKr
        } else if lower.starts_with("ru") {
            Self::RuRu
        } else {
            Self::EnUs
        }
    }

    /// Returns the short BCP-47 tag for this locale.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::ZhCn => "zh-CN",
            Self::ZhTw => "zh-TW",
            Self::ZhHk => "zh-HK",
            Self::JaJp => "ja-JP",
            Self::KoKr => "ko-KR",
            Self::RuRu => "ru-RU",
        }
    }

    /// Returns the ordered CJK fallback family names for this locale.
    #[must_use]
    pub const fn font_fallbacks(self) -> &'static [&'static str] {
        font_fallbacks(self)
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.tag())
    }
}

/// Primary Latin/Cyrillic font family name on Windows.
pub const PRIMARY_FONT_FAMILY: &str = "Segoe UI";

/// Returns the ordered CJK fallback font family list for `locale`.
///
/// The ordering prevents mixed-region Han glyph shapes when rendering multilingual UI text.
#[must_use]
pub const fn font_fallbacks(locale: Locale) -> &'static [&'static str] {
    match locale {
        Locale::ZhCn => &[
            "Microsoft YaHei UI",
            "Microsoft JhengHei UI",
            "Yu Gothic UI",
            "Malgun Gothic",
        ],
        Locale::ZhTw | Locale::ZhHk => &[
            "Microsoft JhengHei UI",
            "Microsoft YaHei UI",
            "Yu Gothic UI",
            "Malgun Gothic",
        ],
        Locale::JaJp => &[
            "Yu Gothic UI",
            "Meiryo UI",
            "Microsoft YaHei UI",
            "Malgun Gothic",
        ],
        Locale::KoKr => &[
            "Malgun Gothic",
            "Microsoft YaHei UI",
            "Yu Gothic UI",
        ],
        Locale::EnUs | Locale::RuRu => &[
            "Segoe UI",
            "Microsoft YaHei UI",
            "Yu Gothic UI",
            "Malgun Gothic",
        ],
    }
}

/// Builds a [`Font`] configured with the preferred primary family name for `locale` and `weight`.
///
/// Note: `cosmic-text` performs glyph fallback against installed system fonts automatically.
/// For Latin/Cyrillic text `Segoe UI` is preferred; for CJK locales the locale's top UI font
/// family is selected so Han glyphs follow the active locale while Latin glyphs remain legible.
#[must_use]
pub fn font_for(locale: Locale, weight: Weight) -> Font {
    let family_name = match locale {
        Locale::ZhCn | Locale::ZhTw | Locale::ZhHk | Locale::JaJp | Locale::KoKr => {
            font_fallbacks(locale)[0]
        }
        Locale::EnUs | Locale::RuRu => PRIMARY_FONT_FAMILY,
    };

    Font {
        family: Family::Name(family_name),
        weight,
        ..Font::DEFAULT
    }
}

/// Metro typographic hierarchy levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextScale {
    /// Welcome headings and large KPI numbers (`36px`, Light, `1.15`).
    Hero,
    /// Primary page title (`28px`, Light, `1.20`).
    PageTitle,
    /// Pivot bar secondary tabs (`20px`, Light, `1.25`).
    Pivot,
    /// Section, flyout, and dialog headings (`16px`, SemiBold, `1.30`).
    SectionTitle,
    /// Card title (`15px`, SemiBold, `1.30`).
    CardTitle,
    /// Body text, form labels, button labels (`14px`, Regular, `1.45`).
    Body,
    /// Metadata, paths, version strings (`12px`, Regular, `1.35`).
    Caption,
    /// Compact status/channel/permission badge (`11px`, SemiBold, `1.20`).
    Badge,
}

impl TextScale {
    /// Font size in logical pixels.
    #[must_use]
    pub const fn size(self) -> f32 {
        match self {
            Self::Hero => 36.0,
            Self::PageTitle => 28.0,
            Self::Pivot => 20.0,
            Self::SectionTitle => 16.0,
            Self::CardTitle => 15.0,
            Self::Body => 14.0,
            Self::Caption => 12.0,
            Self::Badge => 11.0,
        }
    }

    /// Preferred font weight.
    #[must_use]
    pub const fn weight(self) -> Weight {
        match self {
            Self::Hero | Self::PageTitle | Self::Pivot => Weight::Light,
            Self::SectionTitle | Self::CardTitle | Self::Badge => Weight::Semibold,
            Self::Body | Self::Caption => Weight::Normal,
        }
    }

    /// Relative line-height multiplier.
    #[must_use]
    pub const fn line_height(self) -> f32 {
        match self {
            Self::Hero => 1.15,
            Self::PageTitle => 1.20,
            Self::Pivot => 1.25,
            Self::SectionTitle | Self::CardTitle => 1.30,
            Self::Body => 1.45,
            Self::Caption => 1.35,
            Self::Badge => 1.20,
        }
    }
}

fn scaled_text<'a>(
    content: impl text::IntoFragment<'a>,
    scale: TextScale,
    locale: Locale,
) -> Text<'a, MetroTheme> {
    text(content)
        .size(scale.size())
        .line_height(LineHeight::Relative(scale.line_height()))
        .font(font_for(locale, scale.weight()))
}

/// Creates a `Hero` (`36px Light`) text element.
pub fn hero<'a>(content: impl text::IntoFragment<'a>, locale: Locale) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::Hero, locale)
}

/// Creates a `PageTitle` (`28px Light`) text element.
pub fn page_title<'a>(
    content: impl text::IntoFragment<'a>,
    locale: Locale,
) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::PageTitle, locale)
}

/// Creates a `Pivot` (`20px Light`) text element.
pub fn pivot<'a>(content: impl text::IntoFragment<'a>, locale: Locale) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::Pivot, locale)
}

/// Creates a `SectionTitle` (`16px SemiBold`) text element.
pub fn section_title<'a>(
    content: impl text::IntoFragment<'a>,
    locale: Locale,
) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::SectionTitle, locale)
}

/// Creates a `CardTitle` (`15px SemiBold`) text element.
pub fn card_title<'a>(
    content: impl text::IntoFragment<'a>,
    locale: Locale,
) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::CardTitle, locale)
}

/// Creates a `Body` (`14px Regular`) text element.
pub fn body<'a>(content: impl text::IntoFragment<'a>, locale: Locale) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::Body, locale)
}

/// Creates a `Caption` (`12px Regular`) text element.
pub fn caption<'a>(content: impl text::IntoFragment<'a>, locale: Locale) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::Caption, locale)
}

/// Creates a `Badge` (`11px SemiBold`) text element.
pub fn badge_text<'a>(
    content: impl text::IntoFragment<'a>,
    locale: Locale,
) -> Text<'a, MetroTheme> {
    scaled_text(content, TextScale::Badge, locale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cjk_fallback_order_matches_spec() {
        assert_eq!(font_fallbacks(Locale::ZhCn)[0], "Microsoft YaHei UI");
        assert_eq!(font_fallbacks(Locale::ZhCn)[1], "Microsoft JhengHei UI");

        assert_eq!(font_fallbacks(Locale::ZhTw)[0], "Microsoft JhengHei UI");
        assert_eq!(font_fallbacks(Locale::ZhHk)[0], "Microsoft JhengHei UI");
        assert_eq!(font_fallbacks(Locale::ZhTw)[1], "Microsoft YaHei UI");

        assert_eq!(font_fallbacks(Locale::JaJp)[0], "Yu Gothic UI");
        assert_eq!(font_fallbacks(Locale::JaJp)[1], "Meiryo UI");

        assert_eq!(font_fallbacks(Locale::KoKr)[0], "Malgun Gothic");
    }

    #[test]
    fn locale_tag_parsing() {
        assert_eq!(Locale::from_tag("zh-CN"), Locale::ZhCn);
        assert_eq!(Locale::from_tag("zh-TW"), Locale::ZhTw);
        assert_eq!(Locale::from_tag("zh-HK"), Locale::ZhHk);
        assert_eq!(Locale::from_tag("ja-JP"), Locale::JaJp);
        assert_eq!(Locale::from_tag("ko-KR"), Locale::KoKr);
        assert_eq!(Locale::from_tag("ru-RU"), Locale::RuRu);
        assert_eq!(Locale::from_tag("en-US"), Locale::EnUs);
        assert_eq!(Locale::from_tag("fr-FR"), Locale::EnUs);
    }

    #[test]
    fn scale_sizes_match_spec() {
        assert_eq!(TextScale::Hero.size(), 36.0);
        assert_eq!(TextScale::PageTitle.size(), 28.0);
        assert_eq!(TextScale::Pivot.size(), 20.0);
        assert_eq!(TextScale::SectionTitle.size(), 16.0);
        assert_eq!(TextScale::CardTitle.size(), 15.0);
        assert_eq!(TextScale::Body.size(), 14.0);
        assert_eq!(TextScale::Caption.size(), 12.0);
        assert_eq!(TextScale::Badge.size(), 11.0);
    }
}
