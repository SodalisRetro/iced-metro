//! Windows 8 Modern UI segmented `DatePicker` and `TimePicker` widgets.

use std::fmt;
use std::rc::Rc;

use iced::font::Weight;
use iced::widget::{pick_list, row, text};
use iced::{Alignment, Element, Length, Padding};

use crate::style::TextClass;
use crate::theme::{Locale, MetroTheme, TextScale, font_for};

const EN_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Returns `true` if `year` is a proleptic Gregorian leap year.
#[must_use]
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Returns the number of days in `month` (`1..=12`) for the given `year`.
///
/// Returns `0` for out-of-range month values.
#[must_use]
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Calendar date value used by [`DatePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MetroDate {
    /// Four-digit calendar year.
    pub year: i32,
    /// Month in `1..=12`.
    pub month: u8,
    /// Day of month in `1..=days_in_month(year, month)`.
    pub day: u8,
}

impl MetroDate {
    /// Creates a new [`MetroDate`], clamping `month` to `1..=12` and `day` to the valid range for
    /// the resulting `(year, month)`.
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        let m = if month < 1 {
            1
        } else if month > 12 {
            12
        } else {
            month
        };
        let max_day = days_in_month(year, m);
        let d = if day < 1 {
            1
        } else if day > max_day {
            max_day
        } else {
            day
        };
        Self {
            year,
            month: m,
            day: d,
        }
    }

    /// Returns a copy with `year` updated and `day` re-clamped if needed (e.g. Feb 29 -> Feb 28).
    #[must_use]
    pub const fn with_year(self, year: i32) -> Self {
        Self::new(year, self.month, self.day)
    }

    /// Returns a copy with `month` updated and `day` re-clamped if needed (e.g. Jan 31 -> Feb 28).
    #[must_use]
    pub const fn with_month(self, month: u8) -> Self {
        Self::new(self.year, month, self.day)
    }

    /// Returns a copy with `day` updated and clamped to the valid range for the current month.
    #[must_use]
    pub const fn with_day(self, day: u8) -> Self {
        Self::new(self.year, self.month, day)
    }

    /// Strictly parses a `YYYY-MM-DD` date string, validating month bounds and leap years.
    #[must_use]
    pub fn from_ymd_str(raw: &str) -> Option<Self> {
        let s = raw.trim();
        let bytes = s.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        if !bytes[0..4].iter().all(u8::is_ascii_digit)
            || !bytes[5..7].iter().all(u8::is_ascii_digit)
            || !bytes[8..10].iter().all(u8::is_ascii_digit)
        {
            return None;
        }
        let year: i32 = s[0..4].parse().ok()?;
        let month: u8 = s[5..7].parse().ok()?;
        let day: u8 = s[8..10].parse().ok()?;
        if year < 1 || !(1..=12).contains(&month) {
            return None;
        }
        let max_day = days_in_month(year, month);
        if day < 1 || day > max_day {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Formats this date as `YYYY-MM-DD`.
    #[must_use]
    pub fn to_ymd_string(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl fmt::Display for MetroDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// 24-hour clock time value used by [`TimePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MetroTime {
    /// Hour in `0..=23`.
    pub hour: u8,
    /// Minute in `0..=59`.
    pub minute: u8,
}

impl MetroTime {
    /// Creates a new [`MetroTime`], clamping `hour` to `0..=23` and `minute` to `0..=59`.
    #[must_use]
    pub const fn new(hour: u8, minute: u8) -> Self {
        Self {
            hour: if hour > 23 { 23 } else { hour },
            minute: if minute > 59 { 59 } else { minute },
        }
    }

    /// Returns a copy with `hour` updated and clamped to `0..=23`.
    #[must_use]
    pub const fn with_hour(self, hour: u8) -> Self {
        Self::new(hour, self.minute)
    }

    /// Returns a copy with `minute` updated and clamped to `0..=59`.
    #[must_use]
    pub const fn with_minute(self, minute: u8) -> Self {
        Self::new(self.hour, minute)
    }

    /// Strictly parses an `HH:MM` 24-hour time string.
    #[must_use]
    pub fn from_hm_str(raw: &str) -> Option<Self> {
        let s = raw.trim();
        let bytes = s.as_bytes();
        if bytes.len() != 5 || bytes[2] != b':' {
            return None;
        }
        if !bytes[0..2].iter().all(u8::is_ascii_digit)
            || !bytes[3..5].iter().all(u8::is_ascii_digit)
        {
            return None;
        }
        let hour: u8 = s[0..2].parse().ok()?;
        let minute: u8 = s[3..5].parse().ok()?;
        if hour > 23 || minute > 59 {
            return None;
        }
        Some(Self { hour, minute })
    }

    /// Formats this time as `HH:MM`.
    #[must_use]
    pub fn to_hm_string(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

impl fmt::Display for MetroTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

#[derive(Debug, Clone)]
struct SelectOption<T> {
    value: T,
    label: String,
}

impl<T: PartialEq> PartialEq for SelectOption<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T: Eq> Eq for SelectOption<T> {}

impl<T> fmt::Display for SelectOption<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.label)
    }
}

fn year_label(year: i32, locale: Locale) -> String {
    match locale {
        Locale::ZhCn | Locale::ZhTw | Locale::ZhHk | Locale::JaJp => format!("{year:04}年"),
        Locale::KoKr => format!("{year:04}년"),
        Locale::EnUs | Locale::RuRu => format!("{year:04}"),
    }
}

fn month_label(month: u8, locale: Locale) -> String {
    match locale {
        Locale::ZhCn | Locale::ZhTw | Locale::ZhHk | Locale::JaJp => format!("{month:02}月"),
        Locale::KoKr => format!("{month:02}월"),
        Locale::EnUs => EN_MONTHS
            .get(usize::from(month.saturating_sub(1)))
            .copied()
            .unwrap_or("?")
            .to_string(),
        Locale::RuRu => format!("{month:02}"),
    }
}

fn day_label(day: u8, locale: Locale) -> String {
    match locale {
        Locale::ZhCn | Locale::ZhTw | Locale::ZhHk | Locale::JaJp => format!("{day:02}日"),
        Locale::KoKr => format!("{day:02}일"),
        Locale::EnUs | Locale::RuRu => format!("{day:02}"),
    }
}

fn minute_options(step: u8, current: u8) -> Vec<u8> {
    let step = step.max(1);
    let current = current.min(59);
    let mut mins: Vec<u8> = (0u8..60).step_by(usize::from(step)).collect();
    if !mins.contains(&current) {
        mins.push(current);
        mins.sort_unstable();
    }
    mins
}

/// Segmented Windows 8 Modern UI date picker backed by sharp Metro `pick_list` controls.
///
/// Segment order and labels automatically follow `theme.locale()`:
/// - `zh-CN`, `zh-TW`, `zh-HK`, `ja-JP`: `YYYY年` / `MM月` / `DD日`
/// - `ko-KR`: `YYYY년` / `MM월` / `DD일`
/// - `en-US`: `Mon` / `DD` / `YYYY`
/// - `ru-RU`: `DD` / `MM` / `YYYY`
pub struct DatePicker<'a, Message> {
    value: MetroDate,
    year_start: i32,
    year_end: i32,
    spacing: f32,
    width: Length,
    on_change: Rc<dyn Fn(MetroDate) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> DatePicker<'a, Message> {
    /// Creates a new [`DatePicker`] initialized to `value`.
    pub fn new(value: MetroDate, on_change: impl Fn(MetroDate) -> Message + 'a) -> Self {
        let value = MetroDate::new(value.year, value.month, value.day);
        Self {
            year_start: (value.year - 2).min(2024),
            year_end: (value.year + 10).max(2036),
            value,
            spacing: 8.0,
            width: Length::Fill,
            on_change: Rc::new(on_change),
        }
    }

    /// Sets the selectable inclusive year range. Always expanded to include the current `value.year`.
    #[must_use]
    pub fn year_range(mut self, start: i32, end: i32) -> Self {
        self.year_start = start.min(end);
        self.year_end = start.max(end);
        self
    }

    /// Sets horizontal spacing between the year, month, and day segments.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets the total width of the picker row.
    #[must_use]
    pub fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    /// Renders the [`DatePicker`] into an [`Element`].
    pub fn view(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme> {
        let locale = theme.locale();
        let body_scale = TextScale::Body;
        let font = font_for(locale, body_scale.weight());
        let text_size = body_scale.size();
        let padding = Padding::from([6.0, 10.0]);
        let value = self.value;

        let year_start = self.year_start.min(value.year);
        let year_end = self.year_end.max(value.year);
        let year_opts: Vec<SelectOption<i32>> = (year_start..=year_end)
            .map(|y| SelectOption {
                value: y,
                label: year_label(y, locale),
            })
            .collect();
        let month_opts: Vec<SelectOption<u8>> = (1u8..=12)
            .map(|m| SelectOption {
                value: m,
                label: month_label(m, locale),
            })
            .collect();
        let day_opts: Vec<SelectOption<u8>> = (1u8..=days_in_month(value.year, value.month))
            .map(|d| SelectOption {
                value: d,
                label: day_label(d, locale),
            })
            .collect();

        let (year_w, month_w, day_w) = match self.width {
            Length::Shrink => (Length::Fixed(92.0), Length::Fixed(76.0), Length::Fixed(76.0)),
            _ => (
                Length::FillPortion(4),
                Length::FillPortion(3),
                Length::FillPortion(3),
            ),
        };

        let on_year = Rc::clone(&self.on_change);
        let on_month = Rc::clone(&self.on_change);
        let on_day = self.on_change;

        let year_picker: Element<'a, Message, MetroTheme> = pick_list(
            year_opts,
            Some(SelectOption {
                value: value.year,
                label: year_label(value.year, locale),
            }),
            move |opt: SelectOption<i32>| on_year(value.with_year(opt.value)),
        )
        .font(font)
        .text_size(text_size)
        .padding(padding)
        .width(year_w)
        .into();

        let month_picker: Element<'a, Message, MetroTheme> = pick_list(
            month_opts,
            Some(SelectOption {
                value: value.month,
                label: month_label(value.month, locale),
            }),
            move |opt: SelectOption<u8>| on_month(value.with_month(opt.value)),
        )
        .font(font)
        .text_size(text_size)
        .padding(padding)
        .width(month_w)
        .into();

        let day_picker: Element<'a, Message, MetroTheme> = pick_list(
            day_opts,
            Some(SelectOption {
                value: value.day,
                label: day_label(value.day, locale),
            }),
            move |opt: SelectOption<u8>| on_day(value.with_day(opt.value)),
        )
        .font(font)
        .text_size(text_size)
        .padding(padding)
        .width(day_w)
        .into();

        let segments = match locale {
            Locale::ZhCn | Locale::ZhTw | Locale::ZhHk | Locale::JaJp | Locale::KoKr => {
                row![year_picker, month_picker, day_picker]
            }
            Locale::EnUs => row![month_picker, day_picker, year_picker],
            Locale::RuRu => row![day_picker, month_picker, year_picker],
        };

        segments
            .spacing(self.spacing)
            .align_y(Alignment::Center)
            .width(self.width)
            .into()
    }
}

/// Segmented Windows 8 Modern UI 24-hour time picker (`[ HH ▾ ] : [ MM ▾ ]`).
pub struct TimePicker<'a, Message> {
    value: MetroTime,
    minute_step: u8,
    spacing: f32,
    width: Length,
    on_change: Rc<dyn Fn(MetroTime) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> TimePicker<'a, Message> {
    /// Creates a new [`TimePicker`] initialized to `value`.
    pub fn new(value: MetroTime, on_change: impl Fn(MetroTime) -> Message + 'a) -> Self {
        let value = MetroTime::new(value.hour, value.minute);
        Self {
            value,
            minute_step: 1,
            spacing: 6.0,
            width: Length::Shrink,
            on_change: Rc::new(on_change),
        }
    }

    /// Sets the minute increment step (clamped to at least `1`).
    ///
    /// If the current `value.minute` is not on the step grid, it is still included in sorted order.
    #[must_use]
    pub fn minute_step(mut self, step: u8) -> Self {
        self.minute_step = step.max(1);
        self
    }

    /// Sets horizontal spacing around the colon separator.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets the total width of the picker row.
    #[must_use]
    pub fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    /// Renders the [`TimePicker`] into an [`Element`].
    pub fn view(self, theme: &MetroTheme) -> Element<'a, Message, MetroTheme> {
        let locale = theme.locale();
        let body_scale = TextScale::Body;
        let font = font_for(locale, body_scale.weight());
        let text_size = body_scale.size();
        let padding = Padding::from([6.0, 10.0]);
        let value = self.value;

        let hour_opts: Vec<SelectOption<u8>> = (0u8..24)
            .map(|h| SelectOption {
                value: h,
                label: format!("{h:02}"),
            })
            .collect();
        let minute_opts: Vec<SelectOption<u8>> = minute_options(self.minute_step, value.minute)
            .into_iter()
            .map(|m| SelectOption {
                value: m,
                label: format!("{m:02}"),
            })
            .collect();

        let seg_w = match self.width {
            Length::Shrink => Length::Fixed(82.0),
            Length::Fixed(w) => Length::Fixed(((w - 18.0 - 2.0 * self.spacing).max(120.0)) / 2.0),
            Length::Fill | Length::FillPortion(_) => Length::FillPortion(1),
        };

        let on_hour = Rc::clone(&self.on_change);
        let on_minute = self.on_change;

        let hour_picker: Element<'a, Message, MetroTheme> = pick_list(
            hour_opts,
            Some(SelectOption {
                value: value.hour,
                label: format!("{:02}", value.hour),
            }),
            move |opt: SelectOption<u8>| on_hour(value.with_hour(opt.value)),
        )
        .font(font)
        .text_size(text_size)
        .padding(padding)
        .width(seg_w)
        .into();

        let minute_picker: Element<'a, Message, MetroTheme> = pick_list(
            minute_opts,
            Some(SelectOption {
                value: value.minute,
                label: format!("{:02}", value.minute),
            }),
            move |opt: SelectOption<u8>| on_minute(value.with_minute(opt.value)),
        )
        .font(font)
        .text_size(text_size)
        .padding(padding)
        .width(seg_w)
        .into();

        let separator = text(":")
            .size(text_size)
            .font(font_for(locale, Weight::Semibold))
            .class(TextClass::Secondary);

        row![hour_picker, separator, minute_picker]
            .spacing(self.spacing)
            .align_y(Alignment::Center)
            .width(self.width)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_year_rules() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
        assert!(is_leap_year(2400));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2025));
        assert!(!is_leap_year(2100));
    }

    #[test]
    fn days_in_month_bounds() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        for m in [1, 3, 5, 7, 8, 10, 12] {
            assert_eq!(days_in_month(2025, m), 31);
        }
        for m in [4, 6, 9, 11] {
            assert_eq!(days_in_month(2025, m), 30);
        }
        assert_eq!(days_in_month(2025, 0), 0);
        assert_eq!(days_in_month(2025, 13), 0);
    }

    #[test]
    fn metro_date_clamping() {
        assert_eq!(MetroDate::new(2025, 0, 0), MetroDate::new(2025, 1, 1));
        assert_eq!(MetroDate::new(2025, 13, 99), MetroDate::new(2025, 12, 31));
        assert_eq!(MetroDate::new(2024, 2, 31), MetroDate::new(2024, 2, 29));
        assert_eq!(MetroDate::new(2025, 2, 31), MetroDate::new(2025, 2, 28));

        let leap = MetroDate::new(2024, 2, 29);
        assert_eq!(leap.with_year(2025), MetroDate::new(2025, 2, 28));
        assert_eq!(leap.with_year(2028), MetroDate::new(2028, 2, 29));

        let jan31 = MetroDate::new(2025, 1, 31);
        assert_eq!(jan31.with_month(2), MetroDate::new(2025, 2, 28));
        assert_eq!(jan31.with_month(4), MetroDate::new(2025, 4, 30));
        assert_eq!(
            MetroDate::new(2024, 1, 31).with_month(2),
            MetroDate::new(2024, 2, 29)
        );
        assert_eq!(jan31.with_day(45), MetroDate::new(2025, 1, 31));
        assert_eq!(jan31.with_day(0), MetroDate::new(2025, 1, 1));
    }

    #[test]
    fn metro_date_parse_and_format() {
        let d = MetroDate::from_ymd_str("2024-02-29").expect("valid leap date");
        assert_eq!(d, MetroDate::new(2024, 2, 29));
        assert_eq!(d.to_ymd_string(), "2024-02-29");
        assert_eq!(d.to_string(), "2024-02-29");

        assert_eq!(
            MetroDate::from_ymd_str(" 2027-01-05 "),
            Some(MetroDate::new(2027, 1, 5))
        );
        assert_eq!(MetroDate::from_ymd_str("2025-02-29"), None);
        assert_eq!(MetroDate::from_ymd_str("2024-02-30"), None);
        assert_eq!(MetroDate::from_ymd_str("2024-04-31"), None);
        assert_eq!(MetroDate::from_ymd_str("2024-00-10"), None);
        assert_eq!(MetroDate::from_ymd_str("2024-13-10"), None);
        assert_eq!(MetroDate::from_ymd_str("2024-01-00"), None);
        assert_eq!(MetroDate::from_ymd_str("0000-01-01"), None);
        assert_eq!(MetroDate::from_ymd_str("2024-2-9"), None);
        assert_eq!(MetroDate::from_ymd_str("2024/02/29"), None);
        assert_eq!(MetroDate::from_ymd_str("abcd-01-01"), None);
        assert_eq!(MetroDate::from_ymd_str("2024-01-01T00:00"), None);
    }

    #[test]
    fn metro_time_clamping_parse_and_format() {
        assert_eq!(MetroTime::new(24, 60), MetroTime::new(23, 59));
        assert_eq!(MetroTime::new(9, 5).with_hour(30), MetroTime::new(23, 5));
        assert_eq!(MetroTime::new(9, 5).with_minute(99), MetroTime::new(9, 59));

        let t = MetroTime::from_hm_str("09:05").expect("valid time");
        assert_eq!(t, MetroTime::new(9, 5));
        assert_eq!(t.to_hm_string(), "09:05");
        assert_eq!(t.to_string(), "09:05");
        assert_eq!(MetroTime::from_hm_str("00:00"), Some(MetroTime::new(0, 0)));
        assert_eq!(
            MetroTime::from_hm_str("23:59"),
            Some(MetroTime::new(23, 59))
        );

        assert_eq!(MetroTime::from_hm_str("24:00"), None);
        assert_eq!(MetroTime::from_hm_str("12:60"), None);
        assert_eq!(MetroTime::from_hm_str("9:05"), None);
        assert_eq!(MetroTime::from_hm_str("09:5"), None);
        assert_eq!(MetroTime::from_hm_str("09-05"), None);
        assert_eq!(MetroTime::from_hm_str("aa:bb"), None);
    }

    #[test]
    fn minute_options_respect_step_and_include_off_step_current() {
        assert_eq!(minute_options(1, 7).len(), 60);
        assert_eq!(minute_options(0, 7).len(), 60);
        assert_eq!(minute_options(15, 30), vec![0, 15, 30, 45]);
        assert_eq!(minute_options(15, 22), vec![0, 15, 22, 30, 45]);
        assert_eq!(minute_options(20, 5), vec![0, 5, 20, 40]);
        assert_eq!(minute_options(60, 12), vec![0, 12]);
        assert_eq!(minute_options(15, 99), vec![0, 15, 30, 45, 59]);
    }
}
