//! Optional platform integration for detecting OS light/dark theme and accent color.

use iced::Color;

use crate::theme::ResolvedMode;

#[cfg(all(feature = "system-theme", target_os = "windows"))]
mod windows;

/// Detected system appearance settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SystemThemeInfo {
    /// Resolved light or dark mode.
    pub mode: ResolvedMode,
    /// Optional OS accent color if detected.
    pub accent: Option<Color>,
}

impl Default for SystemThemeInfo {
    fn default() -> Self {
        Self {
            mode: ResolvedMode::Dark,
            accent: None,
        }
    }
}

/// Converts a Windows DWM `AccentColor` registry DWORD (`0xAABBGGRR`) to an opaque sRGB [`Color`].
#[must_use]
pub const fn color_from_abgr_dword(abgr: u32) -> Color {
    let r = (abgr & 0xFF) as f32 / 255.0;
    let g = ((abgr >> 8) & 0xFF) as f32 / 255.0;
    let b = ((abgr >> 16) & 0xFF) as f32 / 255.0;
    Color { r, g, b, a: 1.0 }
}

/// Detects the current operating system theme mode and accent color.
///
/// On non-Windows targets, when the `system-theme` feature is disabled, or if
/// registry probing fails, safely returns `ResolvedMode::Dark` and `accent: None`.
#[must_use]
pub fn detect_system_theme() -> SystemThemeInfo {
    #[cfg(all(feature = "system-theme", target_os = "windows"))]
    {
        windows::detect_windows_theme()
    }
    #[cfg(not(all(feature = "system-theme", target_os = "windows")))]
    {
        SystemThemeInfo::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_windows_abgr_accent_dword() {
        // #0078D7 in ABGR (0xFF_D7_78_00)
        let color = color_from_abgr_dword(0xFF_D7_78_00);
        assert!((color.r - 0.0).abs() < 1e-4);
        assert!((color.g - (0x78 as f32 / 255.0)).abs() < 1e-4);
        assert!((color.b - (0xD7 as f32 / 255.0)).abs() < 1e-4);
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn detect_never_panics() {
        let info = detect_system_theme();
        assert!(matches!(info.mode, ResolvedMode::Light | ResolvedMode::Dark));
    }
}
