//! Interactive `iced-metro` acceptance showcase replicating a horizontal multi-product layout,
//! full Layer 1 / Layer 2 widget gallery, priority list, and live theme debugger.
//!
//! All product/instance mock data lives strictly in this example crate consumer.

mod i18n;
mod png_writer;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

use iced::keyboard::{self, Key};
use iced::widget::{
    button, checkbox, column, container, markdown, pick_list, radio, row, scrollable, slider, text,
    text_input,
};
use iced::window::{self, Id, Screenshot};
use iced::{Alignment, Color, Element, Length, Padding, Size, Subscription, Task};

use iced_metro::style::TextClass;
use iced_metro::style::button::{self as metro_btn, ButtonClass};
use iced_metro::style::container::{self as metro_container, ContainerClass};
use iced_metro::style::markdown as metro_md;
use iced_metro::style::progress_bar::{self as metro_pb, ProgressBarClass};
use iced_metro::style::rule;
use iced_metro::style::scrollable::ScrollableClass;
use iced_metro::style::toggler::labeled_toggler;
use iced_metro::theme::{
    AccentSource, Locale, MetroAccent, MetroTheme, Semantic, TextScale, ThemeMode, contrast_ratio,
    font_for, rgb_hex, typography,
};
use iced_metro::widget::{
    BadgeStyle, BadgeVariant, CommandBar, CommandItem, ContentDialog, Flyout, GridBreakpoints,
    InfoBar, MetroCard, NavIndicatorStyle, NavItem, PivotBar, PivotTab, PriorityItem, PriorityList,
    ProgressDots, ProgressDotsState, StripEdge, Transition, VerticalNavRail, WindowChrome,
    WindowChromeAction, badge, handle_window_chrome_action, responsive_card_grid,
    window_chrome_resize_frame,
};

fn main() -> iced::Result {
    iced::application(GalleryApp::new, GalleryApp::update, GalleryApp::view)
        .title(GalleryApp::title)
        .theme(GalleryApp::theme)
        .subscription(GalleryApp::subscription)
        .window(window::Settings {
            size: Size::new(1120.0, 700.0),
            min_size: Some(Size::new(860.0, 560.0)),
            decorations: true,
            ..window::Settings::default()
        })
        .run()
}

struct CliOptions {
    page: NavPage,
    locale: Locale,
    theme_mode: ThemeMode,
    screenshot: Option<PathBuf>,
}

impl CliOptions {
    fn from_env() -> Self {
        let mut opts = Self {
            page: NavPage::Overview,
            locale: Locale::ZhCn,
            theme_mode: ThemeMode::Dark,
            screenshot: None,
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--page" => {
                    if let Some(val) = args.next() {
                        opts.page = match val.to_ascii_lowercase().as_str() {
                            "gallery" | "controls" => NavPage::Gallery,
                            "routes" => NavPage::Routes,
                            "settings" => NavPage::Settings,
                            "about" => NavPage::About,
                            _ => NavPage::Overview,
                        };
                    }
                }
                "--locale" => {
                    if let Some(val) = args.next() {
                        opts.locale = Locale::from_tag(&val);
                    }
                }
                "--theme" => {
                    if let Some(val) = args.next() {
                        opts.theme_mode = match val.to_ascii_lowercase().as_str() {
                            "light" => ThemeMode::Light,
                            "system" => ThemeMode::System,
                            _ => ThemeMode::Dark,
                        };
                    }
                }
                "--screenshot" => {
                    if let Some(val) = args.next() {
                        opts.screenshot = Some(PathBuf::from(val));
                    }
                }
                _ => {}
            }
        }
        opts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavPage {
    Overview,
    Gallery,
    Routes,
    Settings,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProductFilter {
    All,
    Platform,
    MirKorabley,
    MirTankov,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemState {
    UpToDate,
    UpdateAvailable,
    NotInstalled,
}

#[derive(Debug, Clone)]
struct MockInstance {
    id: usize,
    name: String,
    category: ProductFilter,
    channel: &'static str,
    requires_elevation: bool,
    state: ItemState,
    version: String,
    preset: String,
    path: String,
    strip_color: Color,
    progress: Option<f32>,
    localized: bool,
    shortcut: bool,
}

#[derive(Debug, Clone)]
struct MockRoute {
    id: usize,
    name: &'static str,
    endpoint: &'static str,
    enabled: bool,
    latency_ms: u32,
}

#[derive(Debug, Clone)]
enum DialogKind {
    ElevationConfirm { target: String, action: String },
    UninstallConfirm { target: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RadioChoice {
    Balanced,
    Minimal,
    Verbose,
}

impl RadioChoice {
    fn label(self, s: &i18n::Strings) -> &'static str {
        match self {
            Self::Balanced => s.radio_balanced,
            Self::Minimal => s.radio_minimal,
            Self::Verbose => s.radio_verbose,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    WindowOpened(Id),
    NavSelected(NavPage),
    FilterSelected(ProductFilter),
    ToggleSelectInstance(usize),
    ClearSelection,
    OpenConfigFlyout(usize),
    CloseFlyout,
    OpenElevationDialog { target: String, action: String },
    OpenUninstallDialog(String),
    ConfirmDialog,
    CloseDialog,
    DismissInfoBar,
    TriggerScan,
    TriggerBatchAction(&'static str),
    ToggleInstanceLocalized(usize, bool),
    ToggleInstanceShortcut(usize, bool),
    ChangeInstancePreset(usize, String),
    // Routes page
    ToggleRoute(usize, bool),
    MoveRouteUp(usize),
    MoveRouteDown(usize),
    ToggleRouteTest,
    // Controls gallery page
    GalleryInputChanged(String),
    GalleryTogglerChanged(bool),
    GalleryCheckboxChanged(bool),
    GalleryRadioSelected(RadioChoice),
    GalleryPickSelected(String),
    GallerySliderChanged(f32),
    ToggleGalleryDots,
    // Settings / live theme debugger
    SetThemeMode(ThemeMode),
    SetPresetAccent(MetroAccent),
    UseSystemAccent,
    SetCustomR(f32),
    SetCustomG(f32),
    SetCustomB(f32),
    SetNavIndicator(NavIndicatorStyle),
    SetLocale(Locale),
    ToggleCustomChrome(bool),
    WindowChrome(WindowChromeAction),
    ToggleForceCommandBar(bool),
    OpenSampleFlyout,
    // Markdown / animation / keys / screenshot
    MarkdownLinkClicked(markdown::Uri),
    AnimTick(Instant),
    DotsTick(Instant),
    ScreenshotFrame,
    ScreenshotCaptured(Screenshot),
    EscapePressed,
}

struct GalleryApp {
    window_id: Option<Id>,
    theme_mode: ThemeMode,
    accent_source: AccentSource,
    custom_rgb: [f32; 3],
    locale: Locale,
    nav_indicator: NavIndicatorStyle,
    use_custom_chrome: bool,
    theme: MetroTheme,

    page: NavPage,
    filter: ProductFilter,
    show_info_bar: bool,
    instances: Vec<MockInstance>,
    selected_ids: BTreeSet<usize>,
    force_command_bar: bool,

    flyout_transition: Transition,
    flyout_instance_id: Option<usize>,

    dialog_transition: Transition,
    active_dialog: Option<DialogKind>,

    scan_dots: ProgressDotsState,
    route_dots: ProgressDotsState,
    gallery_dots: ProgressDotsState,

    routes: Vec<MockRoute>,

    gallery_input: String,
    gallery_toggled: bool,
    gallery_checked: bool,
    gallery_radio: RadioChoice,
    gallery_pick: String,
    gallery_slider: f32,

    markdown_items: Vec<markdown::Item>,
    about_markdown: Vec<markdown::Item>,
    last_event: Option<String>,

    screenshot_path: Option<PathBuf>,
    screenshot_frames_remaining: u8,
    screenshot_requested: bool,
}

impl GalleryApp {
    fn new() -> (Self, Task<Message>) {
        let cli = CliOptions::from_env();
        let theme_mode = cli.theme_mode;
        let accent_source = AccentSource::Preset(MetroAccent::BlazeOrange);
        let locale = cli.locale;
        let theme = MetroTheme::new(theme_mode, accent_source).with_locale(locale);

        let instances = vec![
            MockInstance {
                id: 1,
                name: "Lesta Game Center".into(),
                category: ProductFilter::Platform,
                channel: "LGC",
                requires_elevation: true,
                state: ItemState::UpdateAvailable,
                version: "2.3.14 → 2.4.0".into(),
                preset: "默认简体中文".into(),
                path: "C:\\ProgramData\\Lesta\\GameCenter".into(),
                strip_color: rgb_hex(0xDA532C),
                progress: Some(0.62),
                localized: true,
                shortcut: true,
            },
            MockInstance {
                id: 2,
                name: "MOST (ModStation)".into(),
                category: ProductFilter::Platform,
                channel: "工具",
                requires_elevation: true,
                state: ItemState::NotInstalled,
                version: "1.8.4 (可安装)".into(),
                preset: "默认简体中文".into(),
                path: "C:\\Program Files (x86)\\MOST".into(),
                strip_color: rgb_hex(0x008299),
                progress: None,
                localized: false,
                shortcut: true,
            },
            MockInstance {
                id: 3,
                name: "Mir Korabley".into(),
                category: ProductFilter::MirKorabley,
                channel: "LGC",
                requires_elevation: false,
                state: ItemState::UpToDate,
                version: "14.2.0.9128".into(),
                preset: "精简术语中文".into(),
                path: "D:\\Games\\Mir_Korabley".into(),
                strip_color: rgb_hex(0x0078D7),
                progress: None,
                localized: true,
                shortcut: true,
            },
            MockInstance {
                id: 4,
                name: "Mir Korabley (PTS)".into(),
                category: ProductFilter::MirKorabley,
                channel: "PTS",
                requires_elevation: false,
                state: ItemState::UpdateAvailable,
                version: "14.3.0-pt1 → pt2".into(),
                preset: "默认简体中文".into(),
                path: "D:\\Games\\Mir_Korabley_PT".into(),
                strip_color: rgb_hex(0x603CBA),
                progress: Some(0.28),
                localized: true,
                shortcut: false,
            },
            MockInstance {
                id: 5,
                name: "Mir Korabley".into(),
                category: ProductFilter::MirKorabley,
                channel: "Steam",
                requires_elevation: false,
                state: ItemState::UpToDate,
                version: "14.2.0.9128".into(),
                preset: "默认繁體中文".into(),
                path: "D:\\SteamLibrary\\steamapps\\common\\MK".into(),
                strip_color: rgb_hex(0x00A300),
                progress: None,
                localized: true,
                shortcut: false,
            },
            MockInstance {
                id: 6,
                name: "Mir Tankov".into(),
                category: ProductFilter::MirTankov,
                channel: "LGC",
                requires_elevation: false,
                state: ItemState::UpToDate,
                version: "1.32.1".into(),
                preset: "默认简体中文".into(),
                path: "D:\\Games\\Tanki".into(),
                strip_color: rgb_hex(0x647687),
                progress: None,
                localized: false,
                shortcut: true,
            },
        ];

        let routes = vec![
            MockRoute {
                id: 1,
                name: "腾讯云 CDN (华南)",
                endpoint: "https://cdn-gz.example.invalid/metro",
                enabled: true,
                latency_ms: 28,
            },
            MockRoute {
                id: 2,
                name: "Cloudflare Anycast",
                endpoint: "https://cf.example.invalid/metro",
                enabled: true,
                latency_ms: 94,
            },
            MockRoute {
                id: 3,
                name: "Gitee Releases 镜像",
                endpoint: "https://gitee.com/example/metro",
                enabled: true,
                latency_ms: 61,
            },
            MockRoute {
                id: 4,
                name: "GitHub Releases 直连",
                endpoint: "https://github.com/example/metro",
                enabled: false,
                latency_ms: 245,
            },
        ];

        let md_sample = markdown::parse(
            "### Metro Markdown 预览\n\n支持 `inline code`、[主题强调色链接](https://iced.rs) 与列表：\n\n- 全系统 `0.0` 直角几何\n- 禁用弥散阴影 (`Shadow::default()`)\n- 实时切换 Dark / Light 与自定义强调色\n\n```rust\nlet theme = MetroTheme::dark(AccentSource::Preset(MetroAccent::BlazeOrange));\n```",
        )
        .collect();

        let about_md = markdown::parse(
            "## iced-metro 设计系统 (v0.1.0)\n\n面向 **`iced 0.14`** 的 Windows 8 Modern UI / Metro 主题与元件库。\n\n### 核心验收点\n\n1. **Layer 1 (`style`)**：完整实现内置控件 `Catalog` 与强类型 `Class` 枚举。\n2. **Layer 2 (`widget`)**：提供 12 个通用 Metro 复合元件。\n3. **零业务耦合**：`src/` 不包含任何宿主特定领域概念。\n4. **静置零 CPU**：`ProgressDots` 与 `Transition` 在非激活态返回 `Subscription::none()`。\n\n> 提示：可设置环境变量 `ICED_BACKEND=tiny-skia` 验证纯 CPU 软渲染回退。",
        )
        .collect();

        let app = Self {
            window_id: None,
            theme_mode,
            accent_source,
            custom_rgb: [0.85, 0.33, 0.17],
            locale,
            nav_indicator: NavIndicatorStyle::LeftBar,
            use_custom_chrome: false,
            theme,
            page: cli.page,
            filter: ProductFilter::All,
            show_info_bar: true,
            instances,
            selected_ids: BTreeSet::new(),
            force_command_bar: false,
            flyout_transition: Transition::flyout(false),
            flyout_instance_id: None,
            dialog_transition: Transition::overlay(false),
            active_dialog: None,
            scan_dots: ProgressDotsState::new(false),
            route_dots: ProgressDotsState::new(false),
            gallery_dots: ProgressDotsState::new(true),
            routes,
            gallery_input: "D:\\Games\\Sample_Instance".into(),
            gallery_toggled: true,
            gallery_checked: true,
            gallery_radio: RadioChoice::Balanced,
            gallery_pick: "默认简体中文".into(),
            gallery_slider: 64.0,
            markdown_items: md_sample,
            about_markdown: about_md,
            last_event: None,
            screenshot_path: cli.screenshot,
            screenshot_frames_remaining: 3,
            screenshot_requested: false,
        };

        let startup = window::oldest().then(|opt| match opt {
            Some(id) => Task::done(Message::WindowOpened(id)),
            None => Task::none(),
        });
        (app, startup)
    }

    fn rebuild_theme(&mut self) {
        self.theme =
            MetroTheme::new(self.theme_mode, self.accent_source).with_locale(self.locale);
    }

    fn active_dots_running(&self) -> bool {
        (self.page == NavPage::Overview && self.scan_dots.is_active())
            || (self.page == NavPage::Routes && self.route_dots.is_active())
            || (self.page == NavPage::Gallery && self.gallery_dots.is_active())
    }

    fn title(&self) -> String {
        String::from("iced-metro Gallery — LM Blaze Layout Contract")
    }

    fn theme(&self) -> MetroTheme {
        self.theme.clone()
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = Vec::new();

        if self.flyout_transition.is_active() {
            subs.push(self.flyout_transition.subscription(Message::AnimTick));
        } else if self.dialog_transition.is_active() {
            subs.push(self.dialog_transition.subscription(Message::AnimTick));
        }

        if self.active_dots_running() {
            subs.push(window::frames().map(Message::DotsTick));
        }

        if self.screenshot_path.is_some() && !self.screenshot_requested {
            subs.push(window::frames().map(|_| Message::ScreenshotFrame));
        }

        subs.push(keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: Key::Named(keyboard::key::Named::Escape),
                ..
            } => Some(Message::EscapePressed),
            _ => None,
        }));

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let now = Instant::now();
        match message {
            Message::WindowOpened(id) => {
                self.window_id = Some(id);
            }
            Message::NavSelected(page) => {
                self.page = page;
            }
            Message::FilterSelected(filter) => {
                self.filter = filter;
            }
            Message::ToggleSelectInstance(id) => {
                if !self.selected_ids.remove(&id) {
                    self.selected_ids.insert(id);
                }
            }
            Message::ClearSelection => {
                self.selected_ids.clear();
                self.force_command_bar = false;
            }
            Message::OpenConfigFlyout(id) => {
                self.flyout_instance_id = Some(id);
                self.flyout_transition.set_open(true, now);
            }
            Message::CloseFlyout => {
                self.flyout_transition.set_open(false, now);
            }
            Message::OpenElevationDialog { target, action } => {
                self.active_dialog = Some(DialogKind::ElevationConfirm { target, action });
                self.dialog_transition.set_open(true, now);
            }
            Message::OpenUninstallDialog(target) => {
                self.active_dialog = Some(DialogKind::UninstallConfirm { target });
                self.dialog_transition.set_open(true, now);
            }
            Message::ConfirmDialog => {
                if let Some(dialog) = &self.active_dialog {
                    self.last_event = Some(match dialog {
                        DialogKind::ElevationConfirm { target, action } => {
                            format!("{action} -> {target}")
                        }
                        DialogKind::UninstallConfirm { target } => {
                            format!("Uninstall (mock): {target}")
                        }
                    });
                }
                self.dialog_transition.set_open(false, now);
            }
            Message::CloseDialog => {
                self.dialog_transition.set_open(false, now);
            }
            Message::DismissInfoBar => {
                self.show_info_bar = false;
            }
            Message::TriggerScan => {
                let next = !self.scan_dots.is_active();
                self.scan_dots.set_active(next, now);
                self.last_event = Some(if next {
                    "ProgressDots active (scanning)".into()
                } else {
                    "ProgressDots stopped (idle, 0% CPU)".into()
                });
            }
            Message::TriggerBatchAction(action) => {
                let count = self.selected_ids.len();
                self.last_event = Some(format!("{action} ({count})"));
            }
            Message::ToggleInstanceLocalized(id, val) => {
                if let Some(inst) = self.instances.iter_mut().find(|i| i.id == id) {
                    inst.localized = val;
                }
            }
            Message::ToggleInstanceShortcut(id, val) => {
                if let Some(inst) = self.instances.iter_mut().find(|i| i.id == id) {
                    inst.shortcut = val;
                }
            }
            Message::ChangeInstancePreset(id, preset) => {
                if let Some(inst) = self.instances.iter_mut().find(|i| i.id == id) {
                    inst.preset = preset;
                }
            }
            Message::ToggleRoute(id, enabled) => {
                if let Some(r) = self.routes.iter_mut().find(|r| r.id == id) {
                    r.enabled = enabled;
                }
            }
            Message::MoveRouteUp(idx) => {
                if idx > 0 && idx < self.routes.len() {
                    self.routes.swap(idx, idx - 1);
                }
            }
            Message::MoveRouteDown(idx) => {
                if idx + 1 < self.routes.len() {
                    self.routes.swap(idx, idx + 1);
                }
            }
            Message::ToggleRouteTest => {
                let next = !self.route_dots.is_active();
                self.route_dots.set_active(next, now);
                self.last_event = Some(if next {
                    "Testing route latency...".into()
                } else {
                    "Route latency test stopped.".into()
                });
            }
            Message::GalleryInputChanged(val) => self.gallery_input = val,
            Message::GalleryTogglerChanged(val) => self.gallery_toggled = val,
            Message::GalleryCheckboxChanged(val) => self.gallery_checked = val,
            Message::GalleryRadioSelected(val) => self.gallery_radio = val,
            Message::GalleryPickSelected(val) => self.gallery_pick = val,
            Message::GallerySliderChanged(val) => self.gallery_slider = val,
            Message::ToggleGalleryDots => {
                let next = !self.gallery_dots.is_active();
                self.gallery_dots.set_active(next, now);
            }
            Message::SetThemeMode(mode) => {
                self.theme_mode = mode;
                self.rebuild_theme();
            }
            Message::SetPresetAccent(preset) => {
                self.accent_source = AccentSource::Preset(preset);
                let c = preset.color();
                self.custom_rgb = [c.r, c.g, c.b];
                self.rebuild_theme();
            }
            Message::UseSystemAccent => {
                self.accent_source = AccentSource::System;
                self.rebuild_theme();
            }
            Message::SetCustomR(r) => {
                self.custom_rgb[0] = r;
                self.accent_source = AccentSource::Custom(Color::from_rgb(
                    self.custom_rgb[0],
                    self.custom_rgb[1],
                    self.custom_rgb[2],
                ));
                self.rebuild_theme();
            }
            Message::SetCustomG(g) => {
                self.custom_rgb[1] = g;
                self.accent_source = AccentSource::Custom(Color::from_rgb(
                    self.custom_rgb[0],
                    self.custom_rgb[1],
                    self.custom_rgb[2],
                ));
                self.rebuild_theme();
            }
            Message::SetCustomB(b) => {
                self.custom_rgb[2] = b;
                self.accent_source = AccentSource::Custom(Color::from_rgb(
                    self.custom_rgb[0],
                    self.custom_rgb[1],
                    self.custom_rgb[2],
                ));
                self.rebuild_theme();
            }
            Message::SetNavIndicator(style) => {
                self.nav_indicator = style;
            }
            Message::SetLocale(locale) => {
                self.locale = locale;
                self.rebuild_theme();
            }
            Message::ToggleCustomChrome(enabled) => {
                if self.use_custom_chrome != enabled {
                    self.use_custom_chrome = enabled;
                    if let Some(id) = self.window_id {
                        return window::toggle_decorations(id);
                    }
                }
            }
            Message::WindowChrome(action) => {
                if let Some(id) = self.window_id {
                    return handle_window_chrome_action(id, action);
                }
            }
            Message::ToggleForceCommandBar(val) => {
                self.force_command_bar = val;
            }
            Message::OpenSampleFlyout => {
                if let Some(first) = self.instances.first() {
                    self.flyout_instance_id = Some(first.id);
                    self.flyout_transition.set_open(true, now);
                }
            }
            Message::MarkdownLinkClicked(uri) => {
                self.last_event = Some(format!("Link clicked: {uri}"));
            }
            Message::AnimTick(t) => {
                self.flyout_transition.tick(t);
                self.dialog_transition.tick(t);
            }
            Message::DotsTick(t) => {
                if self.page == NavPage::Overview {
                    self.scan_dots.tick(t);
                }
                if self.page == NavPage::Routes {
                    self.route_dots.tick(t);
                }
                if self.page == NavPage::Gallery {
                    self.gallery_dots.tick(t);
                }
            }
            Message::ScreenshotFrame => {
                if self.screenshot_path.is_some() && !self.screenshot_requested {
                    if self.screenshot_frames_remaining > 0 {
                        self.screenshot_frames_remaining -= 1;
                    } else if let Some(id) = self.window_id {
                        self.screenshot_requested = true;
                        return window::screenshot(id).map(Message::ScreenshotCaptured);
                    }
                }
            }
            Message::ScreenshotCaptured(shot) => {
                if let Some(path) = self.screenshot_path.take()
                    && let Err(err) = png_writer::write_rgba_png(
                        &path,
                        shot.size.width,
                        shot.size.height,
                        &shot.rgba,
                    )
                {
                    eprintln!("Failed to write screenshot {}: {err}", path.display());
                }
                if let Some(id) = self.window_id {
                    return window::close(id);
                }
            }
            Message::EscapePressed => {
                if self.dialog_transition.is_open() {
                    self.dialog_transition.set_open(false, now);
                } else if self.flyout_transition.is_open() {
                    self.flyout_transition.set_open(false, now);
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message, MetroTheme> {
        let theme = &self.theme;
        let locale = theme.locale();
        let s = i18n::ui_strings(locale);

        let update_count = self
            .instances
            .iter()
            .filter(|i| i.state == ItemState::UpdateAvailable)
            .count();

        let nav_rail = VerticalNavRail::new(
            vec![
                NavItem::new(NavPage::Overview, s.nav_overview)
                    .icon("▦")
                    .count(update_count),
                NavItem::new(NavPage::Gallery, s.nav_gallery).icon("⊞"),
                NavItem::new(NavPage::Routes, s.nav_routes).icon("⇅"),
            ],
            self.page,
            Message::NavSelected,
        )
        .width(210.0)
        .indicator_style(self.nav_indicator)
        .header(
            column![
                text("LM BLAZE")
                    .size(TextScale::SectionTitle.size())
                    .font(font_for(locale, iced::font::Weight::Bold))
                    .class(TextClass::Primary),
                typography::caption("iced-metro showcase", locale).class(TextClass::Muted),
            ]
            .spacing(2),
        )
        .bottom_items(vec![
            NavItem::new(NavPage::Settings, s.nav_settings).icon("⚙"),
            NavItem::new(NavPage::About, s.nav_about).icon("ⓘ"),
        ])
        .view(theme);

        let page_body: Element<'_, Message, MetroTheme> = match self.page {
            NavPage::Overview => self.view_overview(theme, s),
            NavPage::Gallery => self.view_gallery(theme, s),
            NavPage::Routes => self.view_routes(theme, s),
            NavPage::Settings => self.view_settings(theme, s),
            NavPage::About => self.view_about(theme, s),
        };

        let content_area = metro_container::canvas(
            scrollable(
                container(page_body)
                    .width(Length::Fill)
                    .padding(Padding::from([24, 28])),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .class(ScrollableClass::Default),
        )
        .width(Length::Fill)
        .height(Length::Fill);

        let workspace = row![nav_rail, content_area]
            .width(Length::Fill)
            .height(Length::Fill);

        let cmd_visible = !self.selected_ids.is_empty() || self.force_command_bar;
        let cmd_summary = if self.selected_ids.is_empty() {
            s.cmd_demo_summary.to_string()
        } else {
            format!("{}", self.selected_ids.len())
        };

        let with_cmd_bar = CommandBar::new(
            cmd_visible,
            vec![
                CommandItem::new("↑", s.cmd_batch_update, Message::TriggerBatchAction(s.cmd_batch_update)),
                CommandItem::new("↓", s.cmd_batch_install, Message::TriggerBatchAction(s.cmd_batch_install)),
                CommandItem::new("×", s.cmd_clear, Message::ClearSelection),
            ],
        )
        .left_summary(cmd_summary)
        .mount(theme, workspace);

        let with_flyout = if self.flyout_transition.is_visible() {
            let body = self.view_flyout_body(theme, s);
            let title = self
                .flyout_instance_id
                .and_then(|id| self.instances.iter().find(|i| i.id == id))
                .map_or(s.action_config, |i| i.name.as_str());

            let footer = row![
                metro_btn::secondary(s.flyout_uninstall).on_press(Message::OpenUninstallDialog(
                    title.to_string(),
                )),
                iced::widget::space::horizontal(),
                metro_btn::primary(s.flyout_done).on_press(Message::CloseFlyout),
            ]
            .align_y(Alignment::Center);

            Flyout::new(&self.flyout_transition, title, body, Message::CloseFlyout)
                .width(380.0)
                .footer(footer)
                .mount(theme, with_cmd_bar)
        } else {
            with_cmd_bar
        };

        let with_dialog = if self.dialog_transition.is_visible() {
            let (title, body_text, semantic, primary_label) = match &self.active_dialog {
                Some(DialogKind::ElevationConfirm { target, action }) => (
                    "UAC",
                    format!("{action}: {target}"),
                    Semantic::Elevated,
                    s.action_update,
                ),
                Some(DialogKind::UninstallConfirm { target }) => (
                    s.flyout_uninstall,
                    target.clone(),
                    Semantic::Danger,
                    s.flyout_uninstall,
                ),
                None => ("Info", String::new(), Semantic::Info, s.flyout_done),
            };

            ContentDialog::new(
                &self.dialog_transition,
                title,
                typography::body(body_text, locale).class(TextClass::Secondary),
            )
            .accent_bar(semantic)
            .primary_action(primary_label, Message::ConfirmDialog)
            .secondary_action(s.dialog_cancel, Message::CloseDialog)
            .on_dismiss(Message::CloseDialog)
            .mount(theme, with_flyout)
        } else {
            with_flyout
        };

        let chrome = WindowChrome::new(
            self.use_custom_chrome,
            "LM Blaze — iced-metro",
            Message::WindowChrome,
        )
        .view(theme);

        let root = column![chrome, with_dialog]
            .width(Length::Fill)
            .height(Length::Fill);

        window_chrome_resize_frame(self.use_custom_chrome, root, Message::WindowChrome)
    }

    fn view_overview(
        &self,
        theme: &MetroTheme,
        s: &'static i18n::Strings,
    ) -> Element<'_, Message, MetroTheme> {
        let locale = theme.locale();
        let status_text = self.last_event.as_deref().unwrap_or(s.event_ready);

        let header = row![
            column![
                typography::page_title(s.overview_title, locale).class(TextClass::Primary),
                typography::caption(status_text, locale).class(TextClass::Muted),
            ]
            .spacing(4)
            .width(Length::Fill),
            metro_btn::secondary(if self.scan_dots.is_active() {
                s.scan_stop
            } else {
                s.scan_start
            })
            .on_press(Message::TriggerScan),
            metro_btn::primary(s.update_all).on_press(Message::OpenElevationDialog {
                target: s.overview_title.into(),
                action: s.update_all.into(),
            }),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let count_for = |f: ProductFilter| -> usize {
            self.instances
                .iter()
                .filter(|i| f == ProductFilter::All || i.category == f)
                .count()
        };

        let pivot = PivotBar::new(
            vec![
                PivotTab::new(ProductFilter::All, s.filter_all)
                    .count(count_for(ProductFilter::All)),
                PivotTab::new(ProductFilter::Platform, s.filter_platform)
                    .count(count_for(ProductFilter::Platform)),
                PivotTab::new(ProductFilter::MirKorabley, "Mir Korabley")
                    .count(count_for(ProductFilter::MirKorabley)),
                PivotTab::new(ProductFilter::MirTankov, "Mir Tankov")
                    .count(count_for(ProductFilter::MirTankov)),
            ],
            self.filter,
            Message::FilterSelected,
        )
        .view(theme);

        let mut col = column![header, rule::divider_h(), pivot]
            .spacing(16)
            .width(Length::Fill);

        if self.scan_dots.is_active() {
            col = col.push(ProgressDots::new(&self.scan_dots).view());
        }

        if self.show_info_bar {
            col = col.push(
                InfoBar::new(Semantic::Elevated, s.info_update_msg)
                    .title(s.info_update_title)
                    .action(
                        s.info_view_details,
                        Message::OpenElevationDialog {
                            target: "Lesta Game Center".into(),
                            action: s.action_update.into(),
                        },
                    )
                    .on_close(Message::DismissInfoBar)
                    .view(theme),
            );
        }

        let filtered: Vec<MockInstance> = self
            .instances
            .iter()
            .filter(|i| self.filter == ProductFilter::All || i.category == self.filter)
            .cloned()
            .collect();

        let selected_ids = self.selected_ids.clone();
        let theme_clone = theme.clone();

        let grid = responsive_card_grid(filtered, GridBreakpoints::default(), move |inst| {
            let is_selected = selected_ids.contains(&inst.id);
            let t = &theme_clone;
            let loc = t.locale();

            let mut badges =
                row![badge(t, inst.channel, BadgeVariant::Neutral, BadgeStyle::Subtle)]
                    .spacing(6);

            if inst.requires_elevation {
                badges = badges.push(badge(
                    t,
                    s.badge_admin,
                    BadgeVariant::Semantic(Semantic::Elevated),
                    BadgeStyle::Subtle,
                ));
            }

            let state_badge = match inst.state {
                ItemState::UpToDate => badge(
                    t,
                    s.badge_latest,
                    BadgeVariant::Semantic(Semantic::Success),
                    BadgeStyle::Subtle,
                ),
                ItemState::UpdateAvailable => badge(
                    t,
                    s.badge_update,
                    BadgeVariant::Semantic(Semantic::Warning),
                    BadgeStyle::Subtle,
                ),
                ItemState::NotInstalled => {
                    badge(t, s.badge_not_installed, BadgeVariant::Neutral, BadgeStyle::Outlined)
                }
            };
            badges = badges.push(state_badge);

            let card_header = column![
                typography::card_title(inst.name.clone(), loc).class(TextClass::Primary),
                badges,
            ]
            .spacing(6);

            let card_body = column![
                typography::caption(format!("{}: {}", s.label_version, inst.version), loc)
                    .class(TextClass::Secondary),
                typography::caption(format!("{}: {}", s.label_preset, inst.preset), loc)
                    .class(TextClass::Secondary),
                typography::caption(inst.path.clone(), loc).class(TextClass::Muted),
            ]
            .spacing(3);

            let mut card = MetroCard::new()
                .accent_strip(inst.strip_color)
                .strip_edge(StripEdge::Left)
                .selected(is_selected)
                .header(card_header)
                .body(card_body)
                .on_press(Message::ToggleSelectInstance(inst.id));

            if let Some(p) = inst.progress {
                card = card.progress(metro_pb::thin(
                    0.0..=1.0,
                    p,
                    if inst.state == ItemState::UpdateAvailable {
                        ProgressBarClass::Warning
                    } else {
                        ProgressBarClass::Accent
                    },
                ));
            }

            let primary_action: Element<'_, Message, MetroTheme> = match inst.state {
                ItemState::UpdateAvailable => metro_btn::primary(s.action_update)
                    .padding(Padding::from([5, 14]))
                    .on_press(Message::OpenElevationDialog {
                        target: inst.name.clone(),
                        action: s.action_update.into(),
                    })
                    .into(),
                ItemState::NotInstalled => metro_btn::primary(s.action_install)
                    .padding(Padding::from([5, 14]))
                    .on_press(Message::OpenElevationDialog {
                        target: inst.name.clone(),
                        action: s.action_install.into(),
                    })
                    .into(),
                ItemState::UpToDate => metro_btn::card_action(s.action_ready)
                    .on_press(Message::ToggleSelectInstance(inst.id))
                    .into(),
            };

            let actions = row![
                primary_action,
                iced::widget::space::horizontal(),
                metro_btn::card_action(s.action_config)
                    .on_press(Message::OpenConfigFlyout(inst.id)),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill);

            card.actions(actions).view(t)
        });

        col.push(grid).into()
    }

    fn view_flyout_body(
        &self,
        theme: &MetroTheme,
        s: &'static i18n::Strings,
    ) -> Element<'_, Message, MetroTheme> {
        let locale = theme.locale();
        let Some(inst) = self
            .flyout_instance_id
            .and_then(|id| self.instances.iter().find(|i| i.id == id))
        else {
            return typography::body("—", locale).into();
        };

        let id = inst.id;
        let presets = vec![
            "默认简体中文".to_string(),
            "精简术语中文".to_string(),
            "默认繁體中文".to_string(),
            "日本語 UI".to_string(),
        ];

        column![
            typography::caption(s.flyout_path, locale).class(TextClass::Muted),
            metro_container::surface(
                typography::caption(inst.path.clone(), locale).class(TextClass::Primary),
            )
            .width(Length::Fill)
            .padding(Padding::from([8, 10])),
            rule::divider_h(),
            typography::section_title(s.flyout_localization, locale).class(TextClass::Primary),
            labeled_toggler(
                theme,
                inst.localized,
                s.toggle_on,
                s.toggle_off,
                move |val| Message::ToggleInstanceLocalized(id, val),
            ),
            typography::caption(s.flyout_preset, locale).class(TextClass::Muted),
            pick_list(presets, Some(inst.preset.clone()), move |preset| {
                Message::ChangeInstancePreset(id, preset)
            })
            .width(Length::Fill),
            rule::divider_h(),
            checkbox(inst.shortcut)
                .label(s.flyout_shortcut)
                .on_toggle(move |val| Message::ToggleInstanceShortcut(id, val)),
        ]
        .spacing(12)
        .width(Length::Fill)
        .into()
    }

    fn view_gallery(
        &self,
        theme: &MetroTheme,
        s: &'static i18n::Strings,
    ) -> Element<'_, Message, MetroTheme> {
        let locale = theme.locale();
        let presets = vec![
            "默认简体中文".to_string(),
            "默认繁體中文".to_string(),
            "日本語 (Yu Gothic UI)".to_string(),
            "한국어 (Malgun Gothic)".to_string(),
        ];

        let buttons_section = metro_container::card(
            column![
                typography::section_title(s.sec_buttons, locale),
                row![
                    metro_btn::primary("Primary").on_press(Message::TriggerScan),
                    metro_btn::secondary("Secondary").on_press(Message::TriggerScan),
                    metro_btn::ghost("Ghost").on_press(Message::TriggerScan),
                    metro_btn::danger("Danger").on_press(Message::OpenUninstallDialog("Sample".into())),
                    metro_btn::danger_outline("DangerOutline")
                        .on_press(Message::OpenUninstallDialog("Sample".into())),
                    metro_btn::card_action("CardAction").on_press(Message::TriggerScan),
                    metro_btn::circle_command(text("↻").size(18.0).line_height(1.0))
                        .on_press(Message::TriggerScan),
                    metro_btn::primary("Disabled"),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(12),
        )
        .width(Length::Fill)
        .padding(16);

        let inputs_section = metro_container::card(
            column![
                typography::section_title(s.sec_forms, locale),
                row![
                    text_input(s.input_placeholder, &self.gallery_input)
                        .on_input(Message::GalleryInputChanged)
                        .padding(Padding::from([7, 10]))
                        .width(Length::FillPortion(2)),
                    pick_list(
                        presets,
                        Some(self.gallery_pick.clone()),
                        Message::GalleryPickSelected,
                    )
                    .width(Length::FillPortion(1)),
                ]
                .spacing(12),
                row![
                    labeled_toggler(
                        theme,
                        self.gallery_toggled,
                        s.toggle_on,
                        s.toggle_off,
                        Message::GalleryTogglerChanged,
                    ),
                    checkbox(self.gallery_checked)
                        .label(s.checkbox_label)
                        .on_toggle(Message::GalleryCheckboxChanged),
                    radio(
                        RadioChoice::Balanced.label(s),
                        RadioChoice::Balanced,
                        Some(self.gallery_radio),
                        Message::GalleryRadioSelected,
                    ),
                    radio(
                        RadioChoice::Minimal.label(s),
                        RadioChoice::Minimal,
                        Some(self.gallery_radio),
                        Message::GalleryRadioSelected,
                    ),
                    radio(
                        RadioChoice::Verbose.label(s),
                        RadioChoice::Verbose,
                        Some(self.gallery_radio),
                        Message::GalleryRadioSelected,
                    ),
                ]
                .spacing(20)
                .align_y(Alignment::Center),
                row![
                    typography::caption(format!("Slider: {:.0}%", self.gallery_slider), locale)
                        .width(Length::Fixed(100.0)),
                    slider(0.0..=100.0, self.gallery_slider, Message::GallerySliderChanged)
                        .width(Length::Fill),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            ]
            .spacing(14),
        )
        .width(Length::Fill)
        .padding(16);

        let feedback_section = metro_container::card(
            column![
                typography::section_title(s.sec_feedback, locale),
                metro_pb::thin(0.0..=100.0, self.gallery_slider, ProgressBarClass::Accent),
                metro_pb::thin(0.0..=100.0, 78.0, ProgressBarClass::Success),
                metro_pb::thin(0.0..=100.0, 48.0, ProgressBarClass::Warning),
                metro_pb::thin(0.0..=100.0, 26.0, ProgressBarClass::Danger),
                row![
                    metro_btn::secondary(if self.gallery_dots.is_active() {
                        s.dots_stop
                    } else {
                        s.dots_start
                    })
                    .on_press(Message::ToggleGalleryDots),
                    ProgressDots::new(&self.gallery_dots).view(),
                ]
                .spacing(14)
                .align_y(Alignment::Center),
                row![
                    badge(theme, "Neutral", BadgeVariant::Neutral, BadgeStyle::Filled),
                    badge(theme, "Accent", BadgeVariant::Accent, BadgeStyle::Filled),
                    badge(theme, "Success", BadgeVariant::Semantic(Semantic::Success), BadgeStyle::Subtle),
                    badge(theme, "Warning", BadgeVariant::Semantic(Semantic::Warning), BadgeStyle::Subtle),
                    badge(theme, "Danger", BadgeVariant::Semantic(Semantic::Danger), BadgeStyle::Outlined),
                    badge(theme, s.badge_admin, BadgeVariant::Semantic(Semantic::Elevated), BadgeStyle::Filled),
                ]
                .spacing(8),
                InfoBar::new(Semantic::Info, s.info_sample_info).view(theme),
                InfoBar::new(Semantic::Success, s.info_sample_success).view(theme),
                InfoBar::new(Semantic::Warning, s.info_sample_warning).view(theme),
                InfoBar::new(Semantic::Danger, s.info_sample_danger).view(theme),
                InfoBar::new(Semantic::Elevated, s.info_sample_elevated).view(theme),
            ]
            .spacing(10),
        )
        .width(Length::Fill)
        .padding(16);

        let typography_section = metro_container::card(
            column![
                typography::section_title(s.sec_typography, locale),
                typography::hero("36px Hero · 1,284", locale),
                typography::page_title("28px PageTitle · 简体 / 繁體 / 日本語 / Русский", locale),
                typography::pivot("20px Pivot · 快速切換標籤 / クイック切替", locale),
                typography::section_title("16px SectionTitle · 汉字字形回退与西里尔文字", locale),
                typography::card_title("15px CardTitle · Mir Korabley 14.2.0", locale),
                typography::body(s.typo_body, locale),
                typography::caption("12px Caption · C:\\ProgramData\\Example\\manifest.json", locale)
                    .class(TextClass::Muted),
            ]
            .spacing(6),
        )
        .width(Length::Fill)
        .padding(16);

        let md_section = metro_container::card(
            markdown::view(&self.markdown_items, metro_md::settings(theme))
                .map(Message::MarkdownLinkClicked),
        )
        .width(Length::Fill)
        .padding(16);

        column![
            typography::page_title(s.gallery_title, locale).class(TextClass::Primary),
            rule::divider_h(),
            buttons_section,
            inputs_section,
            feedback_section,
            typography_section,
            md_section,
        ]
        .spacing(16)
        .width(Length::Fill)
        .into()
    }

    fn view_routes(
        &self,
        theme: &MetroTheme,
        s: &'static i18n::Strings,
    ) -> Element<'_, Message, MetroTheme> {
        let locale = theme.locale();

        let header = row![
            column![
                typography::page_title(s.routes_title, locale).class(TextClass::Primary),
                typography::caption(s.routes_subtitle, locale).class(TextClass::Muted),
            ]
            .spacing(4)
            .width(Length::Fill),
            metro_btn::secondary(if self.route_dots.is_active() {
                s.routes_test_stop
            } else {
                s.routes_test_start
            })
            .on_press(Message::ToggleRouteTest),
        ]
        .align_y(Alignment::Center);

        let items = self
            .routes
            .iter()
            .map(|r| {
                let variant = if !r.enabled {
                    BadgeVariant::Neutral
                } else if r.latency_ms < 80 {
                    BadgeVariant::Semantic(Semantic::Success)
                } else if r.latency_ms < 150 {
                    BadgeVariant::Semantic(Semantic::Warning)
                } else {
                    BadgeVariant::Semantic(Semantic::Danger)
                };
                PriorityItem::new(r.id, r.enabled, r.name)
                    .subtitle(r.endpoint)
                    .badge(format!("{} ms", r.latency_ms), variant)
            })
            .collect();

        let mut col = column![header, rule::divider_h()]
            .spacing(16)
            .width(Length::Fill);

        if self.route_dots.is_active() {
            col = col.push(ProgressDots::new(&self.route_dots).view());
        }

        col.push(
            PriorityList::new(
                items,
                Message::ToggleRoute,
                Message::MoveRouteUp,
                Message::MoveRouteDown,
            )
            .view(theme),
        )
        .into()
    }

    fn view_settings(
        &self,
        theme: &MetroTheme,
        s: &'static i18n::Strings,
    ) -> Element<'_, Message, MetroTheme> {
        let locale = theme.locale();
        let a = theme.accent();
        let ratio = contrast_ratio(a.base, a.on_accent);

        let mode_row = row![
            mode_button("Dark", ThemeMode::Dark, self.theme_mode),
            mode_button("Light", ThemeMode::Light, self.theme_mode),
            mode_button("System", ThemeMode::System, self.theme_mode),
        ]
        .spacing(8);

        let mut swatch_row = row![].spacing(8).align_y(Alignment::Center);
        for preset in MetroAccent::ALL {
            let is_selected = self.accent_source == AccentSource::Preset(*preset);
            let swatch = container(
                text(if is_selected { "✓" } else { "" })
                    .size(14.0)
                    .class(TextClass::OnAccent),
            )
            .width(34.0)
            .height(34.0)
            .center_x(34.0)
            .center_y(34.0)
            .class(ContainerClass::Badge {
                background: preset.color(),
                text: iced_metro::contrasting_text_color(preset.color()),
                border: if is_selected {
                    Some(theme.neutral().text_primary)
                } else {
                    None
                },
            });

            swatch_row = swatch_row.push(
                button(swatch)
                    .class(ButtonClass::Ghost)
                    .padding(0)
                    .on_press(Message::SetPresetAccent(*preset)),
            );
        }
        swatch_row = swatch_row.push(
            metro_btn::secondary(s.btn_system_accent).on_press(Message::UseSystemAccent),
        );

        let custom_sliders = column![
            row![
                typography::caption(
                    format!("R: {}", (self.custom_rgb[0] * 255.0).round() as u8),
                    locale,
                )
                .width(Length::Fixed(64.0)),
                slider(0.0..=1.0, self.custom_rgb[0], Message::SetCustomR).step(0.01_f32),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            row![
                typography::caption(
                    format!("G: {}", (self.custom_rgb[1] * 255.0).round() as u8),
                    locale,
                )
                .width(Length::Fixed(64.0)),
                slider(0.0..=1.0, self.custom_rgb[1], Message::SetCustomG).step(0.01_f32),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            row![
                typography::caption(
                    format!("B: {}", (self.custom_rgb[2] * 255.0).round() as u8),
                    locale,
                )
                .width(Length::Fixed(64.0)),
                slider(0.0..=1.0, self.custom_rgb[2], Message::SetCustomB).step(0.01_f32),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            row![
                badge(
                    theme,
                    format!("{}: {ratio:.2}:1", s.label_contrast),
                    if ratio >= 4.5 {
                        BadgeVariant::Semantic(Semantic::Success)
                    } else {
                        BadgeVariant::Semantic(Semantic::Warning)
                    },
                    BadgeStyle::Subtle,
                ),
                metro_btn::primary(s.btn_primary_readability).on_press(Message::OpenSampleFlyout),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(8);

        let mut locale_row = row![].spacing(8);
        for loc in [
            Locale::ZhCn,
            Locale::ZhTw,
            Locale::JaJp,
            Locale::KoKr,
            Locale::EnUs,
            Locale::RuRu,
        ] {
            let active = self.locale == loc;
            locale_row = locale_row.push(
                button(text(loc.tag()).size(13.0))
                    .class(if active {
                        ButtonClass::Primary
                    } else {
                        ButtonClass::Secondary
                    })
                    .padding(Padding::from([8, 12]))
                    .on_press(Message::SetLocale(loc)),
            );
        }

        let nav_row = row![
            button("LeftBar (4px)")
                .class(if self.nav_indicator == NavIndicatorStyle::LeftBar {
                    ButtonClass::Primary
                } else {
                    ButtonClass::Secondary
                })
                .padding(Padding::from([8, 14]))
                .on_press(Message::SetNavIndicator(NavIndicatorStyle::LeftBar)),
            button("FullFill")
                .class(if self.nav_indicator == NavIndicatorStyle::FullFill {
                    ButtonClass::Primary
                } else {
                    ButtonClass::Secondary
                })
                .padding(Padding::from([8, 14]))
                .on_press(Message::SetNavIndicator(NavIndicatorStyle::FullFill)),
        ]
        .spacing(10);

        column![
            typography::page_title(s.settings_title, locale).class(TextClass::Primary),
            rule::divider_h(),
            metro_container::card(
                column![
                    typography::section_title(s.sec_theme_mode, locale),
                    mode_row,
                    typography::section_title(s.sec_accent, locale),
                    swatch_row,
                    custom_sliders,
                ]
                .spacing(14),
            )
            .width(Length::Fill)
            .padding(18),
            metro_container::card(
                column![
                    typography::section_title(s.sec_nav_chrome, locale),
                    nav_row,
                    labeled_toggler(
                        theme,
                        self.use_custom_chrome,
                        s.chrome_custom_on,
                        s.chrome_custom_off,
                        Message::ToggleCustomChrome,
                    ),
                    typography::section_title(s.sec_locale, locale),
                    locale_row,
                ]
                .spacing(14),
            )
            .width(Length::Fill)
            .padding(18),
            metro_container::card(
                column![
                    typography::section_title(s.sec_overlays, locale),
                    row![
                        metro_btn::secondary(s.btn_open_flyout).on_press(Message::OpenSampleFlyout),
                        metro_btn::secondary(s.btn_open_dialog).on_press(
                            Message::OpenElevationDialog {
                                target: "Sample".into(),
                                action: "UAC".into(),
                            },
                        ),
                        metro_btn::secondary(if self.force_command_bar {
                            s.btn_hide_cmdbar
                        } else {
                            s.btn_show_cmdbar
                        })
                        .on_press(Message::ToggleForceCommandBar(!self.force_command_bar)),
                    ]
                    .spacing(10),
                ]
                .spacing(12),
            )
            .width(Length::Fill)
            .padding(18),
        ]
        .spacing(16)
        .width(Length::Fill)
        .into()
    }

    fn view_about(
        &self,
        theme: &MetroTheme,
        s: &'static i18n::Strings,
    ) -> Element<'_, Message, MetroTheme> {
        let locale = theme.locale();
        let status_text = self.last_event.as_deref().unwrap_or(s.event_ready);

        column![
            typography::page_title(s.about_title, locale).class(TextClass::Primary),
            rule::divider_h(),
            metro_container::card(
                markdown::view(&self.about_markdown, metro_md::settings(theme))
                    .map(Message::MarkdownLinkClicked),
            )
            .width(Length::Fill)
            .padding(20),
            metro_container::card(
                column![
                    typography::section_title(s.sec_recent_event, locale),
                    typography::body(status_text, locale).class(TextClass::Secondary),
                ]
                .spacing(6),
            )
            .width(Length::Fill)
            .padding(18),
        ]
        .spacing(16)
        .width(Length::Fill)
        .into()
    }
}

fn mode_button<'a>(
    label: &'static str,
    mode: ThemeMode,
    current: ThemeMode,
) -> iced::widget::Button<'a, Message, MetroTheme> {
    button(text(label).size(14.0))
        .class(if mode == current {
            ButtonClass::Primary
        } else {
            ButtonClass::Secondary
        })
        .padding(Padding::from([8, 16]))
        .on_press(Message::SetThemeMode(mode))
}
