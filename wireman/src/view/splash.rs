use ratatui::prelude::*;
use ratatui::widgets::{Block, BorderType, Padding};
use std::time::{Duration, Instant};
use wireman_theme::Theme;

const FADE: Duration = Duration::from_millis(350);

const SPLASH: Duration = Duration::from_millis(1500);

const BLINK_INTERVAL: Duration = Duration::from_millis(400);

/// How long the start screen and the fade into the app take.
pub const SPLASH_DURATION: Duration = SPLASH.saturating_add(FADE);

// Each glyph is drawn with half blocks, so two pixel rows make one terminal row.
type Glyph = [&'static str; 6];

const PROMPT: Glyph = ["##  ", " ## ", "  ##", "  ##", " ## ", "##  "];

const NAME: [Glyph; 7] = [
    ["     ", "#   #", "#   #", "# # #", "# # #", " # # "],
    [" # ", "   ", "## ", " # ", " # ", "###"],
    ["     ", "# ## ", "##  #", "#    ", "#    ", "#    "],
    ["     ", " ### ", "#   #", "#####", "#    ", " ####"],
    ["     ", "## # ", "# # #", "# # #", "# # #", "# # #"],
    ["     ", " ### ", "    #", " ####", "#   #", " ####"],
    ["     ", "# ## ", "##  #", "#   #", "#   #", "#   #"],
];

const CURSOR: Glyph = ["###", "###", "###", "###", "###", "###"];

const NO_CURSOR: Glyph = ["   ", "   ", "   ", "   ", "   ", "   "];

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

    fn glyphs(&self) -> Vec<(Glyph, Style)> {
        let theme = Theme::global();
        let blinks = self.since.elapsed().as_millis() / BLINK_INTERVAL.as_millis();
        let cursor = if blinks.is_multiple_of(2) {
            CURSOR
        } else {
            NO_CURSOR
        };

        let mut glyphs = vec![(PROMPT, theme.highlight.focused), (NO_CURSOR, Style::new())];
        glyphs.extend(NAME.map(|glyph| (glyph, theme.base.focused)));
        glyphs.push((NO_CURSOR, Style::new()));
        glyphs.push((cursor, theme.highlight.focused));
        glyphs
    }
}

impl Widget for Splash {
    #[allow(clippy::cast_possible_truncation)]
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let text = Text::from(half_blocks(&self.glyphs()));

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme.border.focused)
            .padding(Padding::symmetric(3, 1));
        let width = text.width() as u16 + 8;
        let height = text.height() as u16 + 4;
        let splash = area.centered(
            Constraint::Length(width.min(area.width)),
            Constraint::Length(height.min(area.height)),
        );

        let inner = block.inner(splash);
        block.render(splash, buf);
        text.render(inner, buf);
        fade(area, buf, self.opacity());
    }
}

/// Draws the glyphs side by side, with one pixel of space between them.
fn half_blocks(glyphs: &[(Glyph, Style)]) -> Vec<Line<'static>> {
    (0..3)
        .map(|row| {
            let mut spans = Vec::new();
            for (glyph, style) in glyphs {
                let top = glyph[row * 2].chars();
                let bottom = glyph[row * 2 + 1].chars();
                let pixels: String = top
                    .zip(bottom)
                    .map(|pixels| match pixels {
                        ('#', '#') => '█',
                        ('#', _) => '▀',
                        (_, '#') => '▄',
                        _ => ' ',
                    })
                    .collect();
                spans.push(Span::raw(" "));
                spans.push(Span::styled(pixels, *style));
            }
            spans.remove(0);
            Line::from(spans)
        })
        .collect()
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
