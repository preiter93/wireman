use super::util::spans_from_keys;
use crate::keymap;
use crate::model::MessagesModel;
use crate::widgets::editor::TextEditor;
use edtui::{EditorTheme, EditorView};
use ratatui::layout::Constraint::{Length, Min};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Clear, Padding, Paragraph, Wrap};
use wireman_config::config::Keymap;
use wireman_theme::Theme;

const MAX_WIDTH: u16 = 72;

const PLACEHOLDER: &str = "Describe the request, or press Enter to just fill it";

const NO_INSTRUCTIONS: &str =
    "None yet. Add rules for every request to [ai] in wireman.toml, like instructions = \"Use UUIDv7 for ids.\"";

pub struct AiDialog<'a> {
    pub editor: &'a mut TextEditor,
    pub method: String,
    pub instructions: Option<&'a str>,
}

impl<'a> AiDialog<'a> {
    /// Returns the dialog if it is open.
    pub fn new(messages: &'a mut MessagesModel) -> Option<Self> {
        let method = messages.selected_method.as_ref();
        let config = messages.config.ai.as_ref();
        Some(Self {
            method: method
                .map(|method| method.name().to_string())
                .unwrap_or_default(),
            instructions: config.and_then(|config| config.instructions.as_deref()),
            editor: messages.ai.dialog.as_mut()?,
        })
    }

    #[allow(clippy::cast_possible_truncation)]
    pub fn area(&self, area: Rect) -> Rect {
        let width = MAX_WIDTH.min(area.width.saturating_sub(4));
        let border_and_padding = 4;

        let instructions = self
            .instructions()
            .line_count(width.saturating_sub(border_and_padding)) as u16;
        let height = (border_and_padding + 2 + instructions).min(area.height);

        let x = area.x + (area.width - width) / 2;
        let y = area.y + (area.height - height) / 2;
        Rect::new(x, y, width, height)
    }

    fn render_input(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let [prompt, text] = Layout::horizontal([Length(2), Min(0)]).areas(area);
        Span::styled("❯", theme.highlight.focused).render(prompt, buf);

        let is_empty = self.editor.get_text_raw().is_empty();
        let editor_theme = EditorTheme::default()
            .base(theme.base.focused)
            .cursor_style(theme.base.focused.reversed())
            .selection_style(theme.highlight.focused.reversed())
            .hide_status_line();
        EditorView::new(&mut self.editor.state)
            .wrap(false)
            .theme(editor_theme)
            .render(text, buf);

        if is_empty {
            let [_, placeholder] = Layout::horizontal([Length(1), Min(0)]).areas(text);
            Span::styled(PLACEHOLDER, theme.base.unfocused.italic()).render(placeholder, buf);
        }
    }

    fn instructions(&self) -> Paragraph<'static> {
        let theme = Theme::global();
        let heading = Line::styled("Instructions", theme.title.unfocused);
        let lines: Vec<Line> = match self.instructions.filter(|text| !text.trim().is_empty()) {
            Some(instructions) => instructions
                .lines()
                .map(|line| Line::styled(line.to_string(), theme.base.unfocused))
                .collect(),
            None => vec![Line::styled(NO_INSTRUCTIONS, theme.base.unfocused.italic())],
        };

        Paragraph::new(std::iter::once(heading).chain(lines).collect::<Vec<_>>())
            .wrap(Wrap { trim: false })
    }

    fn keys(&self) -> Line<'static> {
        let escape = if keymap::get() == Keymap::Vim && self.editor.insert_mode() {
            "Normal"
        } else {
            "Cancel"
        };
        let mut keys = vec![Span::raw(" ")];
        keys.extend(spans_from_keys(&[("⏎", "Fill"), ("Esc", escape)]));
        Line::from(keys)
    }
}

impl Widget for AiDialog<'_> {
    fn render(mut self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let block = Block::bordered()
            .border_style(theme.border.focused)
            .border_type(theme.border.border_type_focused)
            .style(theme.base.focused)
            .title_top(Line::from(format!(" ✨ Fill {} ", self.method)).centered())
            .title_bottom(self.keys().right_aligned())
            .title_style(theme.title.focused)
            .padding(Padding::uniform(1));

        let inner = block.inner(area);
        Clear.render(area, buf);
        block.render(area, buf);

        let [input, _, instructions] =
            Layout::vertical([Length(1), Length(1), Min(0)]).areas(inner);
        self.render_input(input, buf);
        self.instructions().render(instructions, buf);
    }
}
