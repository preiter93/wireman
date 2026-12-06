use crate::context::{AppContext, MessagesTab};
use crate::keymap;
use crate::widgets::help::{self, HelpGroup};
use crossterm::event::MouseEvent;
use ratatui::backend::Backend;
use ratatui::layout::Direction;
use ratatui::Terminal;
use std::fmt;
use wireman_event_handler::{EventHandler, KeyCode, KeyEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseEvents {
    PrevTab,
    GoToRequest,
    CopyAsGrpCurl,
    CopyAsWiremanCall,
    CopyResponse,
    IncreaseSize,
    DecreaseSize,
    ToggleMainSplit,
    ToggleMetadata,
}

impl fmt::Display for ResponseEvents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let display_str = match self {
            ResponseEvents::PrevTab => "Prev Page",
            ResponseEvents::GoToRequest => "Go to Request",
            ResponseEvents::CopyResponse => "Copy Response",
            ResponseEvents::CopyAsGrpCurl => "Copy as cURL",
            ResponseEvents::CopyAsWiremanCall => "Copy as wireman call",
            ResponseEvents::IncreaseSize => "Increase Size",
            ResponseEvents::DecreaseSize => "Decrease Size",
            ResponseEvents::ToggleMainSplit => "Toggle main split",
            ResponseEvents::ToggleMetadata => "Toggle Metadata",
        };
        write!(f, "{display_str}")
    }
}

impl ResponseEventHandler {
    pub fn new() -> Self {
        Self {}
    }
}

pub struct ResponseEventHandler;

impl EventHandler for ResponseEventHandler {
    type Context = AppContext;

    type Event = ResponseEvents;

    fn handle_event(event: &ResponseEvents, ctx: &mut Self::Context) {
        match event {
            ResponseEvents::PrevTab => {
                ctx.tab = ctx.tab.prev();
            }
            ResponseEvents::GoToRequest => {
                ctx.messages_tab = MessagesTab::Request;
            }
            ResponseEvents::CopyAsGrpCurl => {
                ctx.messages.borrow_mut().yank_grpcurl();
                ctx.notify("Copied to clipboard");
            }
            ResponseEvents::CopyAsWiremanCall => {
                ctx.messages.borrow_mut().yank_wireman_call();
                ctx.notify("Copied to clipboard");
            }
            ResponseEvents::CopyResponse => {
                ctx.messages.borrow_mut().yank_response();
                ctx.notify("Copied to clipboard");
            }
            ResponseEvents::IncreaseSize => {
                ctx.messages.borrow_mut().request.decrease_window_size();
            }
            ResponseEvents::DecreaseSize => {
                ctx.messages.borrow_mut().request.increase_window_size();
            }
            ResponseEvents::ToggleMainSplit => {
                let mut ui = ctx.ui.borrow_mut();
                ui.main_split = match ui.main_split {
                    Direction::Vertical => Direction::Horizontal,
                    Direction::Horizontal => Direction::Vertical,
                };
            }
            ResponseEvents::ToggleMetadata => {
                let mut messages = ctx.messages.borrow_mut();
                messages.response.show_metadata = !messages.response.show_metadata;
            }
        }
    }

    fn key_event_mappings(ctx: &Self::Context) -> Vec<(KeyEvent, ResponseEvents)> {
        let disabled_root_events = ctx.disable_root_events;

        let go_to_request = match ctx.ui.borrow().main_split {
            Direction::Vertical => 'K',
            Direction::Horizontal => 'H',
        };

        let mut map = Vec::new();
        if !disabled_root_events {
            map.extend([
                (KeyEvent::shift(KeyCode::BackTab), ResponseEvents::PrevTab),
                (KeyEvent::new(KeyCode::Esc), ResponseEvents::PrevTab),
                (
                    KeyEvent::shift(KeyCode::Char(go_to_request)),
                    ResponseEvents::GoToRequest,
                ),
                (
                    KeyEvent::shift(KeyCode::Char('Y')),
                    ResponseEvents::CopyResponse,
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('y')),
                    ResponseEvents::CopyAsGrpCurl,
                ),
                (
                    KeyEvent::alt(KeyCode::Char('y')),
                    ResponseEvents::CopyAsWiremanCall,
                ),
                (
                    KeyEvent::new(KeyCode::Char('+')),
                    ResponseEvents::IncreaseSize,
                ),
                (
                    KeyEvent::new(KeyCode::Char('-')),
                    ResponseEvents::DecreaseSize,
                ),
                (
                    KeyEvent::alt(KeyCode::Char('s')),
                    ResponseEvents::ToggleMainSplit,
                ),
                (
                    KeyEvent::shift(KeyCode::Char('M')),
                    ResponseEvents::ToggleMetadata,
                ),
            ]);
        }
        keymap::shortcuts(map)
    }

    fn pass_through_key_events<B: Backend>(
        event: &KeyEvent,
        ctx: &mut Self::Context,
        terminal: &mut Terminal<B>,
    ) {
        let mut messages = ctx.messages.borrow_mut();
        let response = messages.response.visible_editor();
        response.on_key(event.clone().into(), terminal);
        ctx.disable_root_events = !response.accepts_shortcuts();
    }

    fn pass_through_mouse_events(event: &MouseEvent, ctx: &mut Self::Context) {
        let mut messages = ctx.messages.borrow_mut();
        let editor = messages.response.visible_editor();
        editor.on_mouse(*event);
        ctx.disable_root_events = !editor.accepts_shortcuts();
    }

    fn pass_through_paste_events(text: String, ctx: &mut Self::Context) {
        let mut messages = ctx.messages.borrow_mut();
        let editor = messages.response.visible_editor();
        editor.on_paste(text);
    }
}

impl HelpGroup for ResponseEvents {
    fn help_group(&self) -> &'static str {
        match self {
            Self::PrevTab | Self::GoToRequest | Self::ToggleMetadata => help::NAVIGATION,
            Self::CopyResponse | Self::CopyAsGrpCurl | Self::CopyAsWiremanCall => help::COPY,
            Self::IncreaseSize | Self::DecreaseSize | Self::ToggleMainSplit => help::LAYOUT,
        }
    }
}
