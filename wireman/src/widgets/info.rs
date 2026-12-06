use luna_grpc::{describe::comment, MessageDescriptor, MethodDescriptor, ServiceDescriptor};
use prost_reflect::{FieldDescriptor, Kind};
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
    pub scroll: usize,
}

#[derive(Clone)]
struct MethodInfo {
    name: String,
    kind: &'static str,
    comment: Option<String>,
    request: MessageInfo,
    response: MessageInfo,
}

#[derive(Clone)]
struct MessageInfo {
    name: String,
    fields: Vec<FieldInfo>,
}

#[derive(Clone)]
struct FieldInfo {
    name: String,
    kind: String,
    comment: Option<String>,
}

impl Info {
    pub fn new(service: &ServiceDescriptor, method: Option<&MethodDescriptor>) -> Self {
        let method = method.map(|method| MethodInfo {
            name: method.name().to_string(),
            kind: method_kind(method),
            comment: comment(&method.parent_file(), method.path()),
            request: MessageInfo::new(&method.input()),
            response: MessageInfo::new(&method.output()),
        });

        Self {
            service: service.full_name().to_string(),
            service_comment: comment(&service.parent_file(), service.path()),
            method,
            scroll: 0,
        }
    }

    /// Returns a centered area that fits the info, at most the given area.
    pub fn area(&self, area: Rect) -> Rect {
        let width = (area.width * 3 / 5).max(40).min(area.width);
        let height = u16::try_from(self.content_height(width) + 4)
            .unwrap_or(u16::MAX)
            .min(area.height);

        Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        )
    }

    /// Keeps the scroll position within the lines that don't fit.
    pub fn clamp_scroll(&mut self, area: Rect) {
        let visible = usize::from(area.height.saturating_sub(4));
        let max_scroll = self.content_height(area.width).saturating_sub(visible);
        self.scroll = self.scroll.min(max_scroll);
    }

    fn content_height(&self, width: u16) -> usize {
        let width = width.saturating_sub(4);
        Paragraph::new(self.lines(width))
            .wrap(Wrap { trim: false })
            .line_count(width)
    }

    fn lines(&self, width: u16) -> Vec<Line<'static>> {
        let theme = Theme::global();
        let heading = |text: &'static str| Line::styled(text, theme.highlight.focused.bold());
        let description = |comment: &Option<String>| match comment {
            Some(comment) => Line::styled(comment.clone(), theme.base.focused),
            None => Line::styled("No description", theme.base.unfocused),
        };

        let mut lines = vec![
            heading("[Service]"),
            Line::styled(self.service.clone(), theme.title.focused),
            description(&self.service_comment),
        ];
        let Some(method) = &self.method else {
            return lines;
        };

        lines.extend([
            Line::from(""),
            heading("[Method]"),
            Line::from(vec![
                Span::styled(method.name.clone(), theme.title.focused),
                Span::styled(format!("  {}", method.kind), theme.base.unfocused),
            ]),
            description(&method.comment),
        ]);
        for (title, message) in [
            ("[Request]", &method.request),
            ("[Response]", &method.response),
        ] {
            lines.extend([
                Line::from(""),
                Line::from(vec![
                    Span::styled(title, theme.highlight.focused.bold()),
                    Span::styled(format!(" {}", message.name), theme.base.unfocused),
                ]),
            ]);
            lines.extend(message.lines(width));
        }
        lines
    }
}

impl MessageInfo {
    fn new(message: &MessageDescriptor) -> Self {
        let fields = message
            .fields()
            .map(|field| FieldInfo {
                name: field.name().to_string(),
                kind: field_kind(&field),
                comment: comment(&field.parent_file(), field.path()),
            })
            .collect();

        Self {
            name: message.full_name().to_string(),
            fields,
        }
    }

    fn lines(&self, width: u16) -> Vec<Line<'static>> {
        let theme = Theme::global();
        if self.fields.is_empty() {
            return vec![Line::styled("No fields", theme.base.unfocused)];
        }

        let name_width = self.fields.iter().map(|field| field.name.len()).max();
        let name_width = name_width.unwrap_or_default();

        let mut lines = Vec::new();
        for field in &self.fields {
            lines.push(Line::from(vec![
                Span::styled(format!("{:<name_width$}  ", field.name), theme.base.focused),
                Span::styled(field.kind.clone(), theme.base.unfocused),
            ]));
            if let Some(comment) = &field.comment {
                for line in wrap(comment, usize::from(width).saturating_sub(2)) {
                    lines.push(Line::styled(
                        format!("  {line}"),
                        theme.base.unfocused.italic(),
                    ));
                }
            }
        }
        lines
    }
}

/// Splits a text into lines of at most `width` characters at word boundaries.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    lines.push(line);
    lines
}

fn method_kind(method: &MethodDescriptor) -> &'static str {
    match (method.is_client_streaming(), method.is_server_streaming()) {
        (false, false) => "unary",
        (false, true) => "server streaming",
        (true, false) => "client streaming",
        (true, true) => "bidirectional streaming",
    }
}

fn field_kind(field: &FieldDescriptor) -> String {
    match field.kind() {
        Kind::Message(entry) if field.is_map() => format!(
            "map<{}, {}>",
            kind_name(&entry.map_entry_key_field().kind()),
            kind_name(&entry.map_entry_value_field().kind())
        ),
        kind if field.is_list() => format!("list of {}", kind_name(&kind)),
        kind => kind_name(&kind),
    }
}

fn kind_name(kind: &Kind) -> String {
    match kind {
        Kind::Double => "double".to_string(),
        Kind::Float => "float".to_string(),
        Kind::Int32 => "int32".to_string(),
        Kind::Int64 => "int64".to_string(),
        Kind::Uint32 => "uint32".to_string(),
        Kind::Uint64 => "uint64".to_string(),
        Kind::Sint32 => "sint32".to_string(),
        Kind::Sint64 => "sint64".to_string(),
        Kind::Fixed32 => "fixed32".to_string(),
        Kind::Fixed64 => "fixed64".to_string(),
        Kind::Sfixed32 => "sfixed32".to_string(),
        Kind::Sfixed64 => "sfixed64".to_string(),
        Kind::Bool => "bool".to_string(),
        Kind::String => "string".to_string(),
        Kind::Bytes => "bytes".to_string(),
        Kind::Message(message) => message.name().to_string(),
        Kind::Enum(enumeration) => enumeration.name().to_string(),
    }
}

impl Widget for Info {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = Theme::global();
        let mut block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme.border.focused)
            .border_type(theme.border.border_type_focused)
            .title_style(theme.title.focused)
            .padding(Padding::uniform(1))
            .title_top(Line::from(" Info ").centered());
        let footer = if self.content_height(area.width) > usize::from(area.height.saturating_sub(4))
        {
            " j/k: Scroll  Esc: Close "
        } else {
            " Esc: Close "
        };
        block = block.title_bottom(Line::from(footer).centered());

        let scroll = u16::try_from(self.scroll).unwrap_or(u16::MAX);
        Paragraph::new(self.lines(area.width.saturating_sub(4)))
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0))
            .style(theme.base.focused)
            .block(block)
            .render(area, buf);
    }
}
