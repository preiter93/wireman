#![allow(clippy::module_name_repetitions, clippy::cast_possible_truncation)]

use crate::context::MessagesTab;
use crate::keymap::hint;
use crate::model::MessagesModel;
use crate::view::history_tab::HistoryTabs;
use crate::widgets::editor::{view_selected, view_unselected};
use edtui::{EditorMode, EditorStatusLine};
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use std::time::{Duration, Instant};

/// The request and response tab
pub struct MessagesPage<'a> {
    pub model: &'a mut MessagesModel,
    pub tab: MessagesTab,
    pub history_tabs_area: Option<&'a mut Option<[Rect; 5]>>,
    pub main_split: Direction,
}

pub const THROBBER_INTERVAL: Duration = Duration::from_millis(80);

const THROBBER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

fn format_elapsed(elapsed: Duration) -> String {
    if elapsed < Duration::from_secs(1) {
        format!("{}ms", elapsed.as_millis())
    } else {
        format!("{:.1}s", elapsed.as_secs_f64())
    }
}

fn render_throbber(since: Instant, text: &str, area: Rect, buf: &mut Buffer) {
    use ratatui::layout::Constraint::{Length, Min};
    let theme = wireman_theme::Theme::global();

    let frames = since.elapsed().as_millis() / THROBBER_INTERVAL.as_millis();
    let frames = usize::try_from(frames).unwrap_or_default();
    let throbber = THROBBER[frames % THROBBER.len()];
    let elapsed = format_elapsed(since.elapsed());

    let inner = area.inner(Margin::new(1, 1));
    let [_, middle, _] = Layout::vertical([Min(0), Length(1), Min(0)]).areas(inner);
    Paragraph::new(format!("{throbber} {text} {elapsed}"))
        .style(theme.base.focused)
        .centered()
        .render(middle, buf);
}

impl MessagesPage<'_> {
    pub fn footer_keys(
        model: &MessagesModel,
        tab: MessagesTab,
    ) -> Vec<(&'static str, &'static str)> {
        if tab == MessagesTab::Request && model.ai.is_running() {
            return vec![("Esc", "Cancel")];
        }

        let accepts_shortcuts = model.request.editor.accepts_shortcuts();
        let mut keys = vec![];
        if tab == MessagesTab::Request {
            keys.push((hint("⏎", "<A-⏎>"), "Request"));
            keys.push((hint("<C-s>", "<C-x>"), "Save"));
            keys.push(("<C-t>", "Reset"));
            if model.config.ai.is_some() {
                keys.push((hint("<C-g>", "<A-g>"), "AI fill"));
            }
        } else {
            keys.push((hint("Y", "<A-w>"), "Copy"));
            keys.push((hint("M", "<A-m>"), "Metadata"));
        }
        if accepts_shortcuts {
            keys.push((hint("<C-e>", "<A-e>"), "Open in Editor"));
        } else {
            keys.push((hint("Esc", "<C-g>"), hint("Normal", "Stop search")));
        }
        keys
    }
}

impl Widget for MessagesPage<'_> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer) {
        use ratatui::layout::Constraint::{Length, Min, Percentage};
        let theme = wireman_theme::Theme::global();
        let sl = u16::from(!theme.hide_status);
        let request_window_size = self.model.request.window_size;
        let [main, status] = Layout::vertical([Min(0), Length(sl)]).areas(area);

        let [request, response] =
            Layout::new(self.main_split, [Percentage(request_window_size), Min(0)]).areas(main);

        // Request
        let key = match self.main_split {
            Direction::Vertical => hint("K", "<A-k>"),
            Direction::Horizontal => hint("H", "<A-h>"),
        };
        let title = format!(" Request ({key}) ");

        let editor = if self.tab == MessagesTab::Request {
            view_selected(&mut self.model.request.editor, title)
        } else {
            view_unselected(&mut self.model.request.editor, title)
        };

        editor.render(request, buf);
        self.model.request.content_area = Some(request);

        if let Some(running_since) = self.model.ai.running_since {
            render_throbber(running_since, "Filling request", request, buf);
        }

        // Request
        let key = match self.main_split {
            Direction::Vertical => hint("J", "<A-j>"),
            Direction::Horizontal => hint("L", "<A-l>"),
        };
        let name = if self.model.response.show_metadata {
            "Metadata"
        } else {
            "Response"
        };
        let title = match self.model.elapsed {
            Some(elapsed) => format!(" {name} ({key}) [{}] ", format_elapsed(elapsed)),
            None => format!(" {name} ({key}) "),
        };

        let editor = if self.tab == MessagesTab::Response {
            view_selected(self.model.response.visible_editor(), title)
        } else {
            view_unselected(self.model.response.visible_editor(), title)
        };

        editor.render(response, buf);
        self.model.response.content_area = Some(response);

        if let Some(waiting_since) = self.model.waiting_since {
            render_throbber(waiting_since, "Waiting for response", response, buf);
        }

        // Status line
        if !theme.hide_status {
            let (mode, search) = match self.tab {
                MessagesTab::Request => (
                    self.model.request.editor.state.mode,
                    self.model.request.editor.state.search_pattern(),
                ),
                MessagesTab::Response => (
                    self.model.response.visible_editor().state.mode,
                    self.model.response.visible_editor().state.search_pattern(),
                ),
            };

            let mut status_line = EditorStatusLine::default()
                .style_mode(theme.highlight.unfocused.reversed())
                .style_search(theme.base.unfocused)
                .style_line(theme.base.unfocused)
                .mode(mode.name());
            if mode == EditorMode::Search {
                status_line = status_line.search(Some(search));
            }

            let [s, h] = Layout::horizontal([Min(0), Length(60)]).areas(status);

            status_line.render(s, buf);

            let mut history = HistoryTabs::new(
                self.model.history.borrow().clone(),
                self.model.selected_method.clone(),
                true,
            );
            if let Some(areas_ref) = self.history_tabs_area {
                history = history.with_tab_areas(areas_ref);
            }
            history.render(h, buf);
        }
    }
}
