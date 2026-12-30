//! Windows registry probing for light/dark theme and DWM accent color.

use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

use crate::platform::{SystemThemeInfo, color_from_abgr_dword};
use crate::theme::ResolvedMode;

pub(super) fn detect_windows_theme() -> SystemThemeInfo {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let mode = hkcu
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
        .map(|val| {
            if val == 0 {
                ResolvedMode::Dark
            } else {
                ResolvedMode::Light
            }
        })
        .unwrap_or(ResolvedMode::Dark);

    let accent = hkcu
        .open_subkey("Software\\Microsoft\\Windows\\DWM")
        .and_then(|key| key.get_value::<u32, _>("AccentColor"))
        .ok()
        .map(color_from_abgr_dword);

    SystemThemeInfo { mode, accent }
}
