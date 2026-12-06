use crate::context::HelpContext;
use crate::keymap::hint;
use ratatui::{
    prelude::{Buffer, Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Borders, Cell, Padding, Row, Table, Widget},
};
use wireman_theme::Theme;

pub const NAVIGATION: &str = "Navigation";
pub const REQUEST: &str = "Request";
pub const COPY: &str = "Copy";
pub const SAVED_REQUESTS: &str = "Saved requests";
pub const HEADERS: &str = "Headers";
pub const SEARCH: &str = "Search";
pub const LAYOUT: &str = "Layout";
pub const OTHER: &str = "Other";

pub trait HelpGroup {
    fn help_group(&self) -> &'static str;
}

type Entry = (String, String);
type Group = (&'static str, Vec<Entry>);

impl HelpContext {
    /// Returns the groups split into two columns of about the same height.
    fn columns(&self) -> [Vec<Group>; 2] {
        let general = vec![
            (hint("?", "F1").to_string(), String::from("Close help")),
            (String::from("F2"), String::from("Show info")),
            (String::from("C-c"), String::from("Quit app")),
        ];
        let groups: Vec<Group> = self
            .groups
            .iter()
            .cloned()
            .chain([("General", general)])
            .collect();

        let split = (0..=groups.len())
            .min_by_key(|&split| {
                column_height(&groups[..split]).max(column_height(&groups[split..]))
            })
            .unwrap_or_default();
        let right = groups[split..].to_vec();
        let left = groups[..split].to_vec();
        [left, right]
    }

    /// Keeps the scroll position within the rows that don't fit.
    pub fn clamp_scroll(&mut self, visible_rows: usize) {
        let rows = self
            .columns()
            .iter()
            .map(|column| column_height(column))
            .max();
        let max_scroll = rows.unwrap_or_default().saturating_sub(visible_rows);
        self.scroll = self.scroll.min(max_scroll);
    }
}

fn column_height(groups: &[Group]) -> usize {
    let rows: usize = groups.iter().map(|(_, entries)| entries.len() + 1).sum();
    rows + groups.len().saturating_sub(1)
}

pub struct HelpDialog {
    columns: [Vec<Group>; 2],
    scroll: usize,
}

impl HelpDialog {
    pub fn new(ctx: &HelpContext) -> Self {
        Self {
            columns: ctx.columns(),
            scroll: ctx.scroll,
        }
    }
}

impl Widget for HelpDialog {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let theme = Theme::global();
        let mut block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme.border.focused)
            .border_type(theme.border.border_type_focused)
            .title_style(theme.title.focused)
            .padding(Padding::horizontal(1))
            .title_top(Line::from(" Help ").centered());

        let height = self
            .columns
            .iter()
            .map(|column| column_height(column))
            .max();
        if height.unwrap_or_default() > block.inner(area).height as usize {
            block = block.title_bottom(Line::from(" j/k: Scroll ").centered());
        }

        let inner = block.inner(area);
        block.render(area, buf);
        let [left_area, right_area] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(inner);

        let widths = [Constraint::Length(18), Constraint::Min(0)];
        for (groups, column_area) in self.columns.into_iter().zip([left_area, right_area]) {
            let mut rows = Vec::new();
            for (group, entries) in groups {
                if !rows.is_empty() {
                    rows.push(Row::new(vec![Cell::from("")]));
                }
                rows.push(Row::new(vec![
                    Cell::from(format!("[{group}]")).style(theme.highlight.focused.bold())
                ]));
                for (key, description) in entries {
                    rows.push(Row::new(vec![
                        Cell::from(key).style(theme.title.focused),
                        Cell::from(description).style(theme.base.focused),
                    ]));
                }
            }

            let rows: Vec<Row> = rows.into_iter().skip(self.scroll).collect();
            Table::new(rows, widths)
                .column_spacing(1)
                .style(theme.base.focused)
                .render(column_area, buf);
        }
    }
}
