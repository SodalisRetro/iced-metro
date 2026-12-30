//! Classic Windows 8 5-dot indeterminate wave progress indicator (`ProgressDots`).

use std::time::Instant;

use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry, Path};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Subscription};

use crate::theme::MetroTheme;

const CYCLE_SECONDS: f32 = 2.6;
const DOT_STAGGER: f32 = 0.08;

/// Animation state for [`ProgressDots`].
///
/// When `active == false`, [`ProgressDotsState::subscription`] returns [`Subscription::none`],
/// guaranteeing zero idle CPU usage.
#[derive(Debug, Clone)]
pub struct ProgressDotsState {
    active: bool,
    started_at: Option<Instant>,
    phase: f32,
}

impl Default for ProgressDotsState {
    fn default() -> Self {
        Self::new(false)
    }
}

impl ProgressDotsState {
    /// Creates a new [`ProgressDotsState`].
    #[must_use]
    pub fn new(active: bool) -> Self {
        Self {
            active,
            started_at: if active { Some(Instant::now()) } else { None },
            phase: 0.0,
        }
    }

    /// Returns whether the wave animation is currently running.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Starts or stops the animation cleanly.
    pub fn set_active(&mut self, active: bool, now: Instant) {
        if self.active == active {
            return;
        }
        self.active = active;
        if active {
            self.started_at = Some(now);
            self.phase = 0.0;
        } else {
            self.started_at = None;
            self.phase = 0.0;
        }
    }

    /// Advances the wave phase using the current timestamp.
    pub fn tick(&mut self, now: Instant) {
        if !self.active {
            return;
        }
        let started = self.started_at.get_or_insert(now);
        let elapsed = now.saturating_duration_since(*started).as_secs_f32();
        self.phase = (elapsed / CYCLE_SECONDS).fract();
    }

    /// Returns the normalized cycle phase in `[0.0, 1.0)`.
    #[must_use]
    pub const fn phase(&self) -> f32 {
        self.phase
    }

    /// Returns display-synced frame ticks while active, and [`Subscription::none`] when stopped.
    pub fn subscription<Message: 'static>(
        &self,
        to_message: impl Fn(Instant) -> Message + Send + Sync + Clone + 'static,
    ) -> Subscription<Message> {
        if self.active {
            iced::window::frames().map(to_message)
        } else {
            Subscription::none()
        }
    }
}

/// Computes `(normalized_x, alpha)` for a single dot at cycle progress `t` in `[0.0, 1.0]`.
///
/// Mirrors the iconic Windows 8 motion curve:
/// - `0.00..0.28`: fast ease-out entry from left edge (`0.0 -> 0.34`)
/// - `0.28..0.68`: slow linear drift across the center (`0.34 -> 0.66`)
/// - `0.68..0.90`: fast ease-in exit to right edge (`0.66 -> 1.0`)
/// - `0.90..1.00`: brief hidden rest
#[must_use]
pub fn dot_position_and_alpha(t: f32) -> Option<(f32, f32)> {
    let t = t.rem_euclid(1.0);
    if t < 0.28 {
        let u = t / 0.28;
        let eased = 1.0 - (1.0 - u).powi(3);
        let x = 0.34 * eased;
        let alpha = (u / 0.18).clamp(0.0, 1.0);
        Some((x, alpha))
    } else if t < 0.68 {
        let u = (t - 0.28) / 0.40;
        let x = 0.34 + 0.32 * u;
        Some((x, 1.0))
    } else if t < 0.90 {
        let u = (t - 0.68) / 0.22;
        let eased = u.powi(3);
        let x = 0.66 + 0.34 * eased;
        let alpha = (1.0 - (u - 0.72) / 0.28).clamp(0.0, 1.0);
        Some((x, alpha))
    } else {
        None
    }
}

/// Win8 classic 5-dot horizontal wave indeterminate progress bar.
pub struct ProgressDots {
    active: bool,
    phase: f32,
    dot_count: usize,
    dot_radius: f32,
    color: Option<Color>,
    width: Length,
}

impl ProgressDots {
    /// Creates a [`ProgressDots`] widget driven by `state`.
    #[must_use]
    pub fn new(state: &ProgressDotsState) -> Self {
        Self {
            active: state.active,
            phase: state.phase,
            dot_count: 5,
            dot_radius: 3.0,
            color: None,
            width: Length::Fill,
        }
    }

    /// Sets the number of dots in the wave (default `5`).
    #[must_use]
    pub const fn dot_count(mut self, count: usize) -> Self {
        self.dot_count = count;
        self
    }

    /// Sets the dot radius in logical pixels (default `3.0`).
    #[must_use]
    pub const fn dot_radius(mut self, radius: f32) -> Self {
        self.dot_radius = radius;
        self
    }

    /// Overrides the dot color (defaults to `theme.accent().base`).
    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the width of the wave track.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Renders this widget into an [`Element`].
    pub fn view<'a, Message: 'a>(self) -> Element<'a, Message, MetroTheme> {
        let height = (self.dot_radius * 2.0 + 4.0).max(10.0);
        let width = self.width;
        Canvas::new(self)
            .width(width)
            .height(Length::Fixed(height))
            .into()
    }
}

impl<Message> canvas::Program<Message, MetroTheme> for ProgressDots {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        theme: &MetroTheme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if !self.active || self.dot_count == 0 {
            return Vec::new();
        }

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let base_color = self.color.unwrap_or(theme.accent().base);
        let pad = self.dot_radius + 1.0;
        let usable_w = (bounds.width - pad * 2.0).max(0.0);
        let cy = bounds.height * 0.5;

        for i in 0..self.dot_count {
            let dot_t = self.phase - (i as f32) * DOT_STAGGER;
            if let Some((norm_x, alpha)) = dot_position_and_alpha(dot_t) {
                let cx = pad + usable_w * norm_x;
                let circle = Path::circle(Point::new(cx, cy), self.dot_radius);
                let fill_color = Color {
                    a: base_color.a * alpha,
                    ..base_color
                };
                frame.fill(&circle, fill_color);
            }
        }

        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn dot_wave_curve_bounds_and_rest() {
        let start = dot_position_and_alpha(0.0).expect("visible at start");
        assert!(start.0 >= 0.0 && start.0 <= 0.05);

        let mid = dot_position_and_alpha(0.48).expect("visible at mid");
        assert!(mid.0 > 0.45 && mid.0 < 0.55);
        assert_eq!(mid.1, 1.0);

        let exit = dot_position_and_alpha(0.85).expect("visible during exit");
        assert!(exit.0 > 0.75 && exit.0 <= 1.0);

        assert!(dot_position_and_alpha(0.95).is_none());
    }

    #[test]
    fn state_updates_only_when_active() {
        let t0 = Instant::now();
        let mut s = ProgressDotsState::new(false);
        s.tick(t0 + Duration::from_secs(1));
        assert_eq!(s.phase(), 0.0);

        s.set_active(true, t0);
        s.tick(t0 + Duration::from_millis(650));
        assert!(s.phase() > 0.2 && s.phase() < 0.3);

        s.set_active(false, t0 + Duration::from_secs(1));
        assert!(!s.is_active());
        assert_eq!(s.phase(), 0.0);
    }
}
