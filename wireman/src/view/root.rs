use super::{
    ai_dialog::AiDialog,
    configuration::ConfigurationDialog,
    headers::HeadersPage,
    messages::MessagesPage,
    selection::SelectionPage,
    splash::{fade, Splash},
    util::spans_from_keys,
};
use crate::{
    context::{AppContext, Tab},
    widgets::{help::HelpDialog, modal::centered_rect},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Clear, Paragraph, Widget},
};
use std::rc::Rc;
use wireman_theme::Theme;

pub struct Root<'a> {
    ctx: &'a mut AppContext,
}

impl<'a> Root<'a> {
    pub fn new(ctx: &'a mut AppContext) -> Self {
        Root { ctx }
    }
}
impl Root<'_> {
    fn render_navbar(&self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        Block::new().style(theme.base.focused).render(area, buf);

        let titles = [" Methods ", " Headers ", " Call "];
        let width = titles
            .iter()
            .map(|title| title.chars().count())
            .sum::<usize>()
            + titles.len()
            - 1;
        let width = u16::try_from(width).unwrap_or_default();
        let [title, tabs] = layout(area, Direction::Horizontal, &[0, width]);

        Paragraph::new(Span::styled("WireMan", theme.highlight.focused).bold()).render(title, buf);

        let mut spans = Vec::new();
        let mut areas = [Rect::default(); 3];
        let mut x = tabs.x;
        for (index, title) in titles.iter().enumerate() {
            if index > 0 {
                let selected = self.ctx.tab.index();
                let separator = if theme.powerline && index - 1 == selected {
                    Span::styled("\u{e0b0}", theme.title.focused)
                } else if theme.powerline && index == selected {
                    Span::styled("\u{e0b0}", theme.title.focused.reversed())
                } else {
                    Span::styled(" ", theme.base.unfocused)
                };
                spans.push(separator);
                x += 1;
            }

            let style = if index == self.ctx.tab.index() {
                theme.title.focused.reversed()
            } else {
                theme.base.unfocused.bold()
            };
            spans.push(Span::styled(*title, style));

            let title_width = u16::try_from(title.chars().count()).unwrap_or_default();
            areas[index] = Rect::new(x, tabs.y, title_width, tabs.height);
            x += title_width;
        }

        Line::from(spans).render(tabs, buf);
        self.ctx.ui.borrow_mut().navbar_tabs = Some(areas);
    }

    fn render_info(&self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let selection = self.ctx.selection.borrow();

        let info = match (
            selection.selected_service().map(|s| s.name().to_string()),
            selection.selected_method().map(|m| m.name().to_string()),
        ) {
            (Some(service), Some(method)) => format!("{service} > {method}"),
            _ => String::new(),
        };

        Paragraph::new(Span::styled(info, theme.base.unfocused)).render(area, buf);

        let mut messages = self.ctx.messages.borrow_mut();
        messages.request.ai_button = None;
        if self.ctx.tab == Tab::Messages && messages.config.ai.is_some() {
            let label = Span::styled("✨ ", theme.highlight.focused);
            let width = u16::try_from(label.width()).unwrap_or_default();
            let button = Rect::new(area.right().saturating_sub(width), area.y, width, 1);
            label.render(button, buf);
            messages.request.ai_button = Some(button);
        }
    }

    fn render_content(&self, area: Rect, buf: &mut Buffer) {
        match self.ctx.tab {
            Tab::Selection => SelectionPage {
                model: &mut self.ctx.selection.borrow_mut(),
                reflection_model: &mut self.ctx.reflection.borrow_mut(),
                tab: self.ctx.selection_tab,
                main_split: self.ctx.ui.borrow().main_split,
            }
            .render(area, buf),
            Tab::Messages => {
                let mut history_tabs_area = self.ctx.ui.borrow().history_tabs;
                MessagesPage {
                    model: &mut self.ctx.messages.borrow_mut(),
                    tab: self.ctx.messages_tab,
                    history_tabs_area: Some(&mut history_tabs_area),
                    main_split: self.ctx.ui.borrow().main_split,
                }
                .render(area, buf);
                self.ctx.ui.borrow_mut().history_tabs = history_tabs_area;
            }
            Tab::Headers => {
                let headers_rc = Rc::clone(&self.ctx.headers);
                let mut history_tabs_area = self.ctx.ui.borrow().history_tabs;
                HeadersPage::new(headers_rc)
                    .with_history_tabs_area(&mut history_tabs_area)
                    .render(area, buf);
                self.ctx.ui.borrow_mut().history_tabs = history_tabs_area;
            }
        };
    }

    fn render_footer(&self, area: Rect, buf: &mut Buffer) {
        if let Some(notice) = self.ctx.notice() {
            let theme = Theme::global();
            Paragraph::new(format!("✓ {notice}"))
                .style(theme.title.focused)
                .alignment(Alignment::Center)
                .render(area, buf);
            return;
        }

        let keys = match self.ctx.tab {
            Tab::Selection => SelectionPage::footer_keys(self.ctx.selection_tab),
            Tab::Messages => {
                MessagesPage::footer_keys(&self.ctx.messages.borrow(), self.ctx.messages_tab)
            }
            Tab::Headers => HeadersPage::footer_keys(&self.ctx.headers.borrow()),
        };
        let spans = spans_from_keys(&keys);
        Paragraph::new(Line::from(spans))
            .alignment(Alignment::Center)
            .render(area, buf);
    }
}

impl Widget for Root<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        Block::new().style(theme.base.focused).render(area, buf);

        let splash = self.ctx.splash();
        if let Some(since) = splash.filter(|since| Splash::is_showing(*since)) {
            Splash { since }.render(area, buf);
            return;
        }

        if theme.hide_footer {
            let [header, info, content] = layout(area, Direction::Vertical, &[1, 1, 0]);
            self.render_navbar(header, buf);
            self.render_info(info, buf);
            self.render_content(content, buf);
        } else {
            let [header, info, content, footer] = layout(area, Direction::Vertical, &[1, 1, 0, 1]);
            self.render_navbar(header, buf);
            self.render_info(info, buf);
            self.render_content(content, buf);
            self.render_footer(footer, buf);
        }

        if self.ctx.tab == Tab::Messages {
            if let Some(dialog) = AiDialog::new(&mut self.ctx.messages.borrow_mut()) {
                let popup_area = dialog.area(area);
                dialog.render(popup_area, buf);
            }
        }

        if let Some(info) = &mut self.ctx.info {
            let popup_area = info.area(area);
            info.clamp_scroll(popup_area);
            Clear.render(popup_area, buf);
            info.clone().render(popup_area, buf);
        }

        if let Some(help_ctx) = &mut self.ctx.help {
            let popup_area = centered_rect(80, 70, area);
            help_ctx.clamp_scroll(popup_area.height.saturating_sub(2) as usize);
            Clear.render(popup_area, buf);
            HelpDialog::new(help_ctx).render(popup_area, buf);
        }

        if self.ctx.configuration.borrow().toggled() {
            let popup_area = centered_rect(80, 70, area);
            Clear.render(popup_area, buf);
            ConfigurationDialog {
                model: &mut self.ctx.configuration.borrow_mut(),
            }
            .render(popup_area, buf);
        }

        if let Some(since) = splash {
            fade(area, buf, Splash::app_opacity(since));
        }
    }
}

/// simple helper method to split an area into multiple sub-areas
pub fn layout<const N: usize>(area: Rect, direction: Direction, sizes: &[u16]) -> [Rect; N] {
    use ratatui::layout::Constraint::{Length, Min};
    let constraints = sizes
        .iter()
        .map(|&h| if h > 0 { Length(h) } else { Min(0) });
    if direction == Direction::Vertical {
        Layout::vertical(constraints).areas(area)
    } else {
        Layout::horizontal(constraints).areas(area)
    }
}
