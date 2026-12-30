//! Responsive 1 / 2 / 3 column card grid (`ResponsiveCardGrid`).

use iced::widget::{Space, column, responsive, row};
use iced::{Element, Length};

use crate::theme::MetroTheme;

/// Width breakpoints controlling how many columns [`responsive_card_grid`] renders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridBreakpoints {
    /// Width threshold switching from 1 column to 2 columns (default `640.0`).
    pub two_columns: f32,
    /// Width threshold switching from 2 columns to 3 columns (default `1020.0`).
    pub three_columns: f32,
    /// Horizontal and vertical gutter spacing between cards (default `16.0`).
    pub spacing: f32,
}

impl Default for GridBreakpoints {
    fn default() -> Self {
        Self {
            two_columns: 640.0,
            three_columns: 1020.0,
            spacing: 16.0,
        }
    }
}

/// Computes the column count (`1`, `2`, or `3`) for a given container width.
#[must_use]
pub fn columns_for_width(width: f32, breakpoints: GridBreakpoints) -> usize {
    if width >= breakpoints.three_columns {
        3
    } else if width >= breakpoints.two_columns {
        2
    } else {
        1
    }
}

/// Renders a responsive card grid that automatically switches between 1, 2, and 3 columns.
///
/// Incomplete trailing rows are padded with empty `FillPortion(1)` placeholders so cards
/// maintain uniform column widths without stretching.
pub fn responsive_card_grid<'a, T, Message>(
    items: Vec<T>,
    breakpoints: GridBreakpoints,
    render_item: impl Fn(&T) -> Element<'a, Message, MetroTheme> + 'a,
) -> Element<'a, Message, MetroTheme>
where
    T: 'a,
    Message: 'a,
{
    responsive(move |size| {
        let cols = columns_for_width(size.width, breakpoints);
        let spacing = breakpoints.spacing;

        let mut grid_col = column![].spacing(spacing).width(Length::Fill);

        for chunk in items.chunks(cols) {
            let mut r = row![].spacing(spacing).width(Length::Fill);
            for item in chunk {
                r = r.push(
                    iced::widget::container(render_item(item))
                        .width(Length::FillPortion(1)),
                );
            }
            for _ in chunk.len()..cols {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
            grid_col = grid_col.push(r);
        }

        grid_col.into()
    })
    .width(Length::Fill)
    .height(Length::Shrink)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_breakpoints_match_spec() {
        let bp = GridBreakpoints::default();
        assert_eq!(columns_for_width(400.0, bp), 1);
        assert_eq!(columns_for_width(639.9, bp), 1);
        assert_eq!(columns_for_width(640.0, bp), 2);
        assert_eq!(columns_for_width(1019.9, bp), 2);
        assert_eq!(columns_for_width(1020.0, bp), 3);
        assert_eq!(columns_for_width(1600.0, bp), 3);
    }

    #[test]
    fn custom_breakpoints() {
        let bp = GridBreakpoints {
            two_columns: 500.0,
            three_columns: 900.0,
            spacing: 12.0,
        };
        assert_eq!(columns_for_width(499.0, bp), 1);
        assert_eq!(columns_for_width(500.0, bp), 2);
        assert_eq!(columns_for_width(900.0, bp), 3);
    }
}
