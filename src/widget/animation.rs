//! Lightweight 2D easing curves and zero-idle-CPU transition helper.

use std::time::{Duration, Instant};

use iced::Subscription;

/// Standard Metro ease-out cubic curve (`0.0..=1.0 -> 0.0..=1.0`).
#[must_use]
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Crisp Metro ease-out exponential curve (`0.0..=1.0 -> 0.0..=1.0`).
#[must_use]
pub fn ease_out_expo(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        1.0
    } else {
        1.0 - 2.0_f32.powf(-10.0 * t)
    }
}

/// State helper driving a 2D open/close transition (e.g. `Flyout`, `ContentDialog`, `CommandBar`).
///
/// When settled (`!is_active()`), [`Transition::subscription`] returns [`Subscription::none`],
/// ensuring zero idle CPU usage.
#[derive(Debug, Clone)]
pub struct Transition {
    duration: Duration,
    open: bool,
    start_value: f32,
    current_value: f32,
    started_at: Option<Instant>,
}

impl Transition {
    /// Creates a new [`Transition`] with the specified animation duration.
    #[must_use]
    pub fn new(duration: Duration, initially_open: bool) -> Self {
        let val = if initially_open { 1.0 } else { 0.0 };
        Self {
            duration,
            open: initially_open,
            start_value: val,
            current_value: val,
            started_at: None,
        }
    }

    /// Creates a `200ms` transition suitable for `Flyout`.
    #[must_use]
    pub fn flyout(initially_open: bool) -> Self {
        Self::new(Duration::from_millis(200), initially_open)
    }

    /// Creates a `180ms` transition suitable for `ContentDialog` and `CommandBar`.
    #[must_use]
    pub fn overlay(initially_open: bool) -> Self {
        Self::new(Duration::from_millis(180), initially_open)
    }

    /// Returns the logical target state.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Sets the target open/closed state and starts animating if it changed.
    pub fn set_open(&mut self, open: bool, now: Instant) {
        if self.open == open {
            return;
        }
        self.open = open;
        self.start_value = self.current_value;
        self.started_at = Some(now);
    }

    /// Immediately jumps to the target state without animating.
    pub fn snap(&mut self, open: bool) {
        self.open = open;
        let val = if open { 1.0 } else { 0.0 };
        self.start_value = val;
        self.current_value = val;
        self.started_at = None;
    }

    /// Advances the transition using the current timestamp.
    pub fn tick(&mut self, now: Instant) {
        let Some(started_at) = self.started_at else {
            return;
        };

        let target = if self.open { 1.0 } else { 0.0 };
        let dur = self.duration.as_secs_f32();
        if dur <= 0.0 {
            self.current_value = target;
            self.started_at = None;
            return;
        }

        let elapsed = now.saturating_duration_since(started_at).as_secs_f32();
        let t = (elapsed / dur).clamp(0.0, 1.0);
        let eased = ease_out_cubic(t);
        self.current_value = self.start_value + (target - self.start_value) * eased;

        if t >= 1.0 {
            self.current_value = target;
            self.started_at = None;
        }
    }

    /// Returns `true` while an animation is actively running.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.started_at.is_some()
    }

    /// Returns `true` when the overlay should remain mounted in the widget tree.
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.open || self.current_value > 0.001
    }

    /// Current eased progress in `[0.0, 1.0]`.
    #[must_use]
    pub const fn progress(&self) -> f32 {
        self.current_value
    }

    /// Emits display-synced frame ticks while animating, and [`Subscription::none`] once settled.
    pub fn subscription<Message: 'static>(
        &self,
        to_message: impl Fn(Instant) -> Message + Send + Sync + Clone + 'static,
    ) -> Subscription<Message> {
        if self.is_active() {
            iced::window::frames().map(to_message)
        } else {
            Subscription::none()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_endpoints_and_monotonicity() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!(ease_out_cubic(0.5) > 0.5);

        assert_eq!(ease_out_expo(0.0), 0.0);
        assert_eq!(ease_out_expo(1.0), 1.0);
        assert!(ease_out_expo(0.5) > 0.9);
    }

    #[test]
    fn transition_settles_and_stops() {
        let t0 = Instant::now();
        let mut tr = Transition::new(Duration::from_millis(200), false);
        assert!(!tr.is_active());
        assert!(!tr.is_visible());

        tr.set_open(true, t0);
        assert!(tr.is_active());
        assert!(tr.is_visible());

        tr.tick(t0 + Duration::from_millis(100));
        assert!(tr.is_active());
        assert!(tr.progress() > 0.5 && tr.progress() < 1.0);

        tr.tick(t0 + Duration::from_millis(250));
        assert!(!tr.is_active());
        assert_eq!(tr.progress(), 1.0);
    }
}
