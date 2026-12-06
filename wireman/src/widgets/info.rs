use luna_grpc::{describe::comment, MethodDescriptor, ServiceDescriptor};
use ratatui::{
    prelude::{Buffer, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Widget, Wrap},
};
use wireman_theme::Theme;

#[derive(Clone)]
pub struct Info {
    service: String,
    service_comment: Option<String>,
    method: Option<MethodInfo>,
}

#[derive(Clone)]
struct MethodInfo {
    name: String,
    kind: &'static str,
    comment: Option<String>,
    request: String,
    response: String,
}

impl Info {
    pub fn new(service: &ServiceDescriptor, method: Option<&MethodDescriptor>) -> Self {
        let method = method.map(|method| MethodInfo {
            name: method.name().to_string(),
            kind: method_kind(method),
            comment: comment(&method.parent_file(), method.path()),
            request: method.input().full_name().to_string(),
            response: method.output().full_name().to_string(),
        });

        Self {
            service: service.full_name().to_string(),
            service_comment: comment(&service.parent_file(), service.path()),
            method,
        }
    }
}

fn method_kind(method: &MethodDescriptor) -> &'static str {
    match (method.is_client_streaming(), method.is_server_streaming()) {
        (false, false) => "unary",
        (false, true) => "server streaming",
        (true, false) => "client streaming",
        (true, true) => "bidirectional streaming",
    }
}

impl Info {
    /// Returns a centered area that fits the info.
    pub fn area(&self, area: Rect) -> Rect {
        let width = (area.width * 3 / 5).max(40).min(area.width);
        let content_width = width.saturating_sub(4);
        let content_height = Paragraph::new(self.lines())
            .wrap(Wrap { trim: false })
            .line_count(content_width);
        let height = u16::try_from(content_height + 4)
            .unwrap_or(u16::MAX)
            .min(area.height);

        Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        )
    }

    fn lines(&self) -> Vec<Line<'static>> {
        let theme = Theme::global();
        let heading = |text: &'static str| Line::styled(text, theme.highlight.focused.bold());
        let description = |comment: &Option<String>| match comment {
            Some(comment) => Line::styled(comment.clone(), theme.base.focused),
            None => Line::styled("No description", theme.base.unfocused),
        };
        let detail = |label: &'static str, value: String| {
            Line::from(vec![
                Span::styled(format!("{label:<10}"), theme.base.unfocused),
                Span::styled(value, theme.base.focused),
            ])
        };

        let mut lines = vec![
            heading("[Service]"),
            Line::styled(self.service.clone(), theme.title.focused),
            description(&self.service_comment),
        ];
        if let Some(method) = &self.method {
            lines.extend([
                Line::from(""),
                heading("[Method]"),
                Line::styled(method.name.clone(), theme.title.focused),
                description(&method.comment),
                Line::from(""),
                detail("Kind", method.kind.to_string()),
                detail("Request", method.request.clone()),
                detail("Response", method.response.clone()),
            ]);
        }
        lines
    }
}

impl Widget for Info {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme.border.focused)
            .border_type(theme.border.border_type_focused)
            .title_style(theme.title.focused)
            .padding(Padding::uniform(1))
            .title_top(Line::from(" Info ").centered())
            .title_bottom(Line::from(" Esc: Close ").centered());

        Paragraph::new(self.lines())
            .wrap(Wrap { trim: false })
            .style(theme.base.focused)
            .block(block)
            .render(area, buf);
    }
}
