use ratatui::layout::Constraint::{Length, Min};
use ratatui::prelude::*;
use std::time::{Duration, Instant};
use tui_big_text::{BigText, PixelSize};
use wireman_theme::Theme;

pub const SPLASH_DURATION: Duration = Duration::from_millis(1600);

const BLINK_INTERVAL: Duration = Duration::from_millis(400);

/// The big `❯ wireman` prompt that greets you on start.
pub struct Splash {
    pub since: Instant,
}

impl Widget for Splash {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let orange = theme.highlight.focused;

        let blinks = self.since.elapsed().as_millis() / BLINK_INTERVAL.as_millis();
        let cursor = if blinks.is_multiple_of(2) { "█" } else { " " };
        let prompt = Line::from(vec![
            Span::styled("> ", orange),
            Span::styled("wireman", theme.base.focused),
            Span::styled(cursor, orange),
        ]);

        // Each character is 8 pixels wide, so fall back to a smaller font on narrow terminals.
        let pixel_size = if area.width >= 84 {
            PixelSize::HalfHeight
        } else {
            PixelSize::Quadrant
        };
        let [_, middle, _] = Layout::vertical([Min(0), Length(4), Min(0)]).areas(area);
        BigText::builder()
            .pixel_size(pixel_size)
            .lines(vec![prompt])
            .centered()
            .build()
            .render(middle, buf);
    }
}
