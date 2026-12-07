use ratatui::layout::Constraint::{Length, Min};
use ratatui::prelude::*;
use std::time::{Duration, Instant};
use wireman_theme::Theme;

const FADE: Duration = Duration::from_millis(350);

const SPLASH: Duration = Duration::from_millis(1500);

const BLINK_INTERVAL: Duration = Duration::from_millis(400);

/// How long the start screen and the fade into the app take.
pub const SPLASH_DURATION: Duration = SPLASH.saturating_add(FADE);

const PROMPT: [&str; 4] = ["╲   ", " ╲  ", " ╱  ", "╱   "];

const NAME: [&str; 4] = [
    "    ·                     ",
    "╷╷╷ ╷ ╭─╴ ╭─╮ ╭┬╮ ╭─╮ ╭─╮ ",
    "│││ │ │   ├─╯ │││ ╭─┤ │ │ ",
    "╰┴╯ ╵ ╵   ╰─╴ ╵╵╵ ╰─┴ ╵ ╵ ",
];

const CURSOR: [&str; 4] = [" ", "▐", "▐", "▐"];

/// The `❯ wireman` prompt that greets you on start.
pub struct Splash {
    pub since: Instant,
}

impl Splash {
    /// Returns how visible the app is while it fades in after the start screen.
    pub fn app_opacity(since: Instant) -> f32 {
        let elapsed = since.elapsed().saturating_sub(SPLASH);
        (elapsed.as_secs_f32() / FADE.as_secs_f32()).min(1.0)
    }

    pub fn is_showing(since: Instant) -> bool {
        since.elapsed() < SPLASH
    }

    fn opacity(&self) -> f32 {
        let elapsed = self.since.elapsed();
        let fade_in = elapsed.as_secs_f32() / FADE.as_secs_f32();
        let fade_out = SPLASH.saturating_sub(elapsed).as_secs_f32() / FADE.as_secs_f32();
        fade_in.min(fade_out).min(1.0)
    }
}

impl Widget for Splash {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let orange = theme.highlight.focused;

        let blinks = self.since.elapsed().as_millis() / BLINK_INTERVAL.as_millis();
        let cursor = if blinks.is_multiple_of(2) {
            CURSOR
        } else {
            [" "; 4]
        };

        let lines: Vec<Line> = (0..4)
            .map(|row| {
                Line::from(vec![
                    Span::styled(PROMPT[row], orange),
                    Span::styled(NAME[row], theme.base.focused),
                    Span::styled(cursor[row], orange),
                ])
            })
            .collect();

        let [_, middle, _] = Layout::vertical([Min(0), Length(4), Min(0)]).areas(area);
        Text::from(lines).centered().render(middle, buf);
        fade(area, buf, self.opacity());
    }
}

/// Blends the text colors of an area into their background.
pub fn fade(area: Rect, buf: &mut Buffer, opacity: f32) {
    if opacity >= 1.0 {
        return;
    }

    for position in area.positions() {
        let cell = &mut buf[position];
        if let (Color::Rgb(r, g, b), Color::Rgb(bg_r, bg_g, bg_b)) = (cell.fg, cell.bg) {
            let blend = |from: u8, to: u8| {
                let value = f32::from(from) + (f32::from(to) - f32::from(from)) * opacity;
                value.round().clamp(0.0, 255.0) as u8
            };
            cell.fg = Color::Rgb(blend(bg_r, r), blend(bg_g, g), blend(bg_b, b));
        }
    }
}
