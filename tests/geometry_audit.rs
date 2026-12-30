//! Integration tests auditing Metro design invariants across Layer 1 `Catalog` implementations.

use iced::overlay::menu;
use iced::widget::{
    button, checkbox, container, pick_list, progress_bar, rule, scrollable, slider, text_input,
    toggler,
};
use iced::Shadow;

use iced_metro::style::button::ButtonClass;
use iced_metro::style::checkbox::CheckboxClass;
use iced_metro::style::container::ContainerClass;
use iced_metro::style::pick_list::{MenuClass, PickListClass};
use iced_metro::style::progress_bar::ProgressBarClass;
use iced_metro::style::rule::RuleClass;
use iced_metro::style::scrollable::ScrollableClass;
use iced_metro::style::slider::SliderClass;
use iced_metro::style::text_input::TextInputClass;
use iced_metro::style::toggler::TogglerClass;
use iced_metro::theme::{AccentSource, MetroAccent, MetroTheme, Semantic};

fn all_themes() -> Vec<MetroTheme> {
    vec![
        MetroTheme::dark(AccentSource::Preset(MetroAccent::BlazeOrange)),
        MetroTheme::light(AccentSource::Preset(MetroAccent::Cobalt)),
    ]
}

fn is_zero_radius(r: iced::border::Radius) -> bool {
    r.top_left == 0.0 && r.top_right == 0.0 && r.bottom_right == 0.0 && r.bottom_left == 0.0
}

#[test]
fn layer1_buttons_enforce_zero_radius_and_shadow_except_circle_command() {
    let classes = [
        ButtonClass::Primary,
        ButtonClass::Secondary,
        ButtonClass::Ghost,
        ButtonClass::Danger,
        ButtonClass::DangerOutline,
        ButtonClass::NavTab {
            active: true,
            full_fill: true,
        },
        ButtonClass::NavTab {
            active: true,
            full_fill: false,
        },
        ButtonClass::NavTab {
            active: false,
            full_fill: false,
        },
        ButtonClass::CardAction,
        ButtonClass::CardSurface { selected: false },
        ButtonClass::CardSurface { selected: true },
        ButtonClass::PivotTab { active: true },
        ButtonClass::PivotTab { active: false },
        ButtonClass::WindowControl { is_close: false },
        ButtonClass::WindowControl { is_close: true },
    ];
    let statuses = [
        button::Status::Active,
        button::Status::Hovered,
        button::Status::Pressed,
        button::Status::Disabled,
    ];

    for theme in all_themes() {
        for class in classes {
            for status in statuses {
                let s = <MetroTheme as button::Catalog>::style(&theme, &class, status);
                assert!(
                    is_zero_radius(s.border.radius),
                    "non-zero radius on {class:?} / {status:?}"
                );
                assert_eq!(s.shadow, Shadow::default(), "shadow on {class:?}");
            }
        }

        // CircleCommand is the intentional rounded button exception.
        let circle = <MetroTheme as button::Catalog>::style(
            &theme,
            &ButtonClass::CircleCommand,
            button::Status::Active,
        );
        assert!(circle.border.radius.top_left > 0.0);
        assert_eq!(circle.shadow, Shadow::default());
    }
}

#[test]
fn layer1_containers_and_controls_enforce_zero_radius_and_shadow() {
    for theme in all_themes() {
        let container_classes = [
            ContainerClass::Transparent,
            ContainerClass::Canvas,
            ContainerClass::Rail,
            ContainerClass::Surface,
            ContainerClass::Card,
            ContainerClass::CardSelected,
            ContainerClass::Flyout,
            ContainerClass::Banner(Semantic::Info),
            ContainerClass::Banner(Semantic::Elevated),
            ContainerClass::DialogBand,
            ContainerClass::Scrim,
            ContainerClass::CommandBar,
            ContainerClass::WindowChrome,
        ];
        for class in container_classes {
            let s = <MetroTheme as container::Catalog>::style(&theme, &class);
            assert!(is_zero_radius(s.border.radius), "container radius on {class:?}");
            assert_eq!(s.shadow, Shadow::default(), "container shadow on {class:?}");
        }

        for status in [
            text_input::Status::Active,
            text_input::Status::Hovered,
            text_input::Status::Focused { is_hovered: false },
            text_input::Status::Disabled,
        ] {
            let s = <MetroTheme as text_input::Catalog>::style(
                &theme,
                &TextInputClass::Default,
                status,
            );
            assert!(is_zero_radius(s.border.radius));
        }

        for status in [
            toggler::Status::Active { is_toggled: true },
            toggler::Status::Active { is_toggled: false },
            toggler::Status::Hovered { is_toggled: true },
            toggler::Status::Disabled { is_toggled: false },
        ] {
            let s = <MetroTheme as toggler::Catalog>::style(&theme, &TogglerClass::Default, status);
            assert!(is_zero_radius(s.border_radius.expect("toggler must set explicit 0.0 radius")));
        }

        for status in [
            checkbox::Status::Active { is_checked: true },
            checkbox::Status::Hovered { is_checked: false },
            checkbox::Status::Disabled { is_checked: true },
        ] {
            let s =
                <MetroTheme as checkbox::Catalog>::style(&theme, &CheckboxClass::Default, status);
            assert!(is_zero_radius(s.border.radius));
        }

        let menu_s = <MetroTheme as menu::Catalog>::style(&theme, &MenuClass::Default);
        assert!(is_zero_radius(menu_s.border.radius));
        assert_eq!(menu_s.shadow, Shadow::default());

        let pick_s = <MetroTheme as pick_list::Catalog>::style(
            &theme,
            &PickListClass::Default,
            pick_list::Status::Opened { is_hovered: false },
        );
        assert!(is_zero_radius(pick_s.border.radius));

        let pb_s = <MetroTheme as progress_bar::Catalog>::style(&theme, &ProgressBarClass::Accent);
        assert!(is_zero_radius(pb_s.border.radius));

        let sc_s = <MetroTheme as scrollable::Catalog>::style(
            &theme,
            &ScrollableClass::Default,
            scrollable::Status::Active {
                is_horizontal_scrollbar_disabled: false,
                is_vertical_scrollbar_disabled: false,
            },
        );
        assert!(is_zero_radius(sc_s.vertical_rail.border.radius));
        assert!(is_zero_radius(sc_s.vertical_rail.scroller.border.radius));
        assert_eq!(sc_s.auto_scroll.shadow, Shadow::default());

        let rule_s = <MetroTheme as rule::Catalog>::style(&theme, &RuleClass::Subtle);
        assert!(is_zero_radius(rule_s.radius));

        let sl_s = <MetroTheme as slider::Catalog>::style(
            &theme,
            &SliderClass::Default,
            slider::Status::Active,
        );
        assert!(is_zero_radius(sl_s.rail.border.radius));
        match sl_s.handle.shape {
            slider::HandleShape::Rectangle { border_radius, .. } => {
                assert!(is_zero_radius(border_radius));
            }
            slider::HandleShape::Circle { .. } => {
                panic!("Metro slider handle must be rectangular");
            }
        }
    }
}
