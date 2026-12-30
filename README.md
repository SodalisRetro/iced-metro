# iced-metro

Windows 8 Modern UI / Metro design system and widget library for **`iced 0.14`**.

## Highlights

- **Strict Metro Geometry**: `0.0` corner radius (except `CircleCommand` and `ProgressDots`) and flat `Shadow::default()`.
- **Dual Theme + Dynamic Accent**: Light, Dark, and System theme modes with 8 preset `MetroAccent` colors, custom RGB colors, and WCAG-adaptive `on_accent` foreground contrast calculation.
- **Layer 1 (`style`)**: Full `iced 0.14` `Catalog` implementations for `button`, `container`, `text`, `text_input`, `toggler`, `checkbox`, `radio`, `pick_list`, `menu`, `progress_bar`, `scrollable`, `rule`, `slider`, plus optional `markdown` and `svg`.
- **Layer 2 (`widget`)**: 12 composite/custom Metro widgets:
  - `VerticalNavRail`, `PivotBar`, `MetroCard`, `ResponsiveCardGrid`
  - `ProgressDots`, `Flyout`, `ContentDialog`, `CommandBar`
  - `InfoBar`, `PriorityList`, `Badge`, `WindowChrome`

## Feature Flags

- `default = []`
- `markdown`: Enable `iced::widget::markdown` Metro style integration.
- `svg`: Enable `iced::widget::svg` Metro `Catalog` classes.
- `system-theme`: Read Windows theme mode and DWM accent color via registry.

## Running the Gallery Example

Use the convenience launcher script (automatically locates VS 2022 `vcvars64.bat` if `link.exe` is not on `PATH` — no need to open the Visual Studio IDE):

```powershell
# Default hardware rendering (wgpu, auto-fallback)
.\scripts\run-gallery.ps1

# Release build (smoothest)
.\scripts\run-gallery.ps1 -Release

# Force pure CPU software rendering (tiny-skia)
.\scripts\run-gallery.ps1 -TinySkia

# Jump straight to a page / locale / theme or capture a screenshot
.\scripts\run-gallery.ps1 -Page gallery -Locale en-us -Theme light
.\scripts\run-gallery.ps1 -Page gallery -Screenshot .\gallery.png
```

Or run via `cargo` directly from a Developer PowerShell:

```powershell
cargo run --example gallery --all-features

# Force CPU software rendering (tiny-skia)
$env:ICED_BACKEND = "tiny-skia"
cargo run --example gallery --all-features
```

> Note on `tiny-skia` performance: `Cargo.toml` sets `opt-level = 3` for `tiny-skia`, `iced_tiny_skia`, `swash`, and `cosmic-text` in the `dev` profile so software rendering stays responsive during debugging. For maximum framerate, pass `-Release` / `--release`.
