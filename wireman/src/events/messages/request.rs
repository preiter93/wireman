use crate::context::{AppContext, MessagesTab};
use crate::keymap;
use crate::widgets::help::{self, HelpGroup};
use crossterm::event::MouseEvent;
use ratatui::backend::Backend;
use ratatui::layout::Direction;
use ratatui::Terminal;
use std::fmt;
use wireman_config::config::Keymap;
use wireman_event_handler::{EventHandler, KeyCode, KeyEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestEvents {
    PrevTab,
    MakeRequest,
    AbortRequest,
    FinishStream,
    GoToResponse,
    CopyAsGrpCurl,
    CopyAsWiremanCall,
    CopyRequest,
    FormatMessage,
    FillWithAi,
    ResetHistory,
    SaveHistory,
    LoadHistory1,
    LoadHistory2,
    LoadHistory3,
    LoadHistory4,
    LoadHistory5,
    IncreaseSize,
    DecreaseSize,
    ToggleMainSplit,
}

impl fmt::Display for RequestEvents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let display_str = match self {
            RequestEvents::PrevTab => "Prev Page",
            RequestEvents::MakeRequest => "Make Request",
            RequestEvents::AbortRequest => "Abort Request",
            RequestEvents::FinishStream => "Finish Stream",
            RequestEvents::GoToResponse => "Go to Response",
            RequestEvents::CopyRequest => "Copy Request",
            RequestEvents::CopyAsGrpCurl => "Copy as cURL",
            RequestEvents::CopyAsWiremanCall => "Copy as wireman call",
            RequestEvents::FormatMessage => "Format Message",
            RequestEvents::FillWithAi => "Fill with AI",
            RequestEvents::ResetHistory => "Reset Request",
            RequestEvents::SaveHistory => "Save Request",
            RequestEvents::LoadHistory1 => "Load History 1",
            RequestEvents::LoadHistory2 => "Load History 2",
            RequestEvents::LoadHistory3 => "Load History 3",
            RequestEvents::LoadHistory4 => "Load History 4",
            RequestEvents::LoadHistory5 => "Load History 5",
            RequestEvents::IncreaseSize => "Increase Size",
            RequestEvents::DecreaseSize => "Decrease Size",
            RequestEvents::ToggleMainSplit => "Toggle main split",
        };
        write!(f, "{display_str}")
    }
}

impl RequestEventHandler {
    pub fn new() -> Self {
        Self {}
    }
}

pub struct RequestEventHandler;

impl EventHandler for RequestEventHandler {
    type Context = AppContext;

    type Event = RequestEvents;

    fn handle_event(event: &RequestEvents, ctx: &mut Self::Context) {
        match event {
            RequestEvents::PrevTab => {
                ctx.tab = ctx.tab.prev();
            }
            RequestEvents::MakeRequest => {
                {
                    let history = &ctx.messages.borrow().history;
                    if history.borrow().autosave {
                        history.borrow_mut().save(&ctx.messages.borrow());
                    }
                }
                ctx.messages.borrow_mut().start_request();
            }
            RequestEvents::AbortRequest => {
                ctx.messages.borrow_mut().abort_request();
            }
            RequestEvents::FinishStream => {
                ctx.messages.borrow_mut().finish_stream();
            }
            RequestEvents::GoToResponse => {
                ctx.messages_tab = MessagesTab::Response;
            }
            RequestEvents::CopyAsGrpCurl => {
                ctx.messages.borrow_mut().yank_grpcurl();
                ctx.notify("Copied to clipboard");
            }
            RequestEvents::CopyAsWiremanCall => {
                ctx.messages.borrow_mut().yank_wireman_call();
                ctx.notify("Copied to clipboard");
            }
            RequestEvents::CopyRequest => {
                ctx.messages.borrow_mut().yank_request();
                ctx.notify("Copied to clipboard");
            }
            RequestEvents::FormatMessage => {
                ctx.messages.borrow_mut().request.editor.format_json();
            }
            RequestEvents::FillWithAi => {
                ctx.messages.borrow_mut().ai.open_dialog();
            }
            RequestEvents::SaveHistory => {
                let messages = ctx.messages.borrow();
                let saved = messages.history.borrow().save(&messages);
                drop(messages);
                if saved {
                    ctx.notify("Request saved");
                }
            }
            RequestEvents::ResetHistory => {
                let method = ctx.messages.borrow().selected_method.clone();
                if let Some(method) = method {
                    ctx.history.borrow_mut().delete(&method);
                    let mut messages = ctx.messages.borrow_mut();
                    messages.request.editor.state.capture();
                    messages.request.load_template(&method);
                    messages.headers.borrow_mut().clear();
                }
            }
            RequestEvents::LoadHistory1 => {
                ctx.messages.borrow_mut().handle_history_reload(1);
            }
            RequestEvents::LoadHistory2 => {
                ctx.messages.borrow_mut().handle_history_reload(2);
            }
            RequestEvents::LoadHistory3 => {
                ctx.messages.borrow_mut().handle_history_reload(3);
            }
            RequestEvents::LoadHistory4 => {
                ctx.messages.borrow_mut().handle_history_reload(4);
            }
            RequestEvents::LoadHistory5 => {
                ctx.messages.borrow_mut().handle_history_reload(5);
            }
            RequestEvents::IncreaseSize => ctx.messages.borrow_mut().request.increase_window_size(),
            RequestEvents::DecreaseSize => ctx.messages.borrow_mut().request.decrease_window_size(),
            RequestEvents::ToggleMainSplit => {
                let mut ui = ctx.ui.borrow_mut();
                ui.main_split = match ui.main_split {
                    Direction::Vertical => Direction::Horizontal,
                    Direction::Horizontal => Direction::Vertical,
                };
            }
        }
    }

    fn key_event_mappings(ctx: &Self::Context) -> Vec<(KeyEvent, RequestEvents)> {
        let disabled_root_events = ctx.disable_root_events;

        let go_to_response = match ctx.ui.borrow().main_split {
            Direction::Vertical => 'J',
            Direction::Horizontal => 'L',
        };

        let send_key = match keymap::get() {
            Keymap::Vim => KeyEvent::new(KeyCode::Enter),
            Keymap::Emacs => KeyEvent::alt(KeyCode::Enter),
        };

        let escape_event = if ctx.messages.borrow().handler.is_some() {
            RequestEvents::AbortRequest
        } else {
            RequestEvents::PrevTab
        };

        let mut map = Vec::new();
        if !disabled_root_events {
            map.extend([
                (KeyEvent::shift(KeyCode::BackTab), RequestEvents::PrevTab),
                (send_key, RequestEvents::MakeRequest),
                (KeyEvent::new(KeyCode::Esc), escape_event),
                (
                    KeyEvent::shift(KeyCode::Char(go_to_response)),
                    RequestEvents::GoToResponse,
                ),
                (
                    KeyEvent::shift(KeyCode::Char('Y')),
                    RequestEvents::CopyRequest,
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('y')),
                    RequestEvents::CopyAsGrpCurl,
                ),
                (
                    KeyEvent::alt(KeyCode::Char('y')),
                    RequestEvents::CopyAsWiremanCall,
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('f')),
                    RequestEvents::FormatMessage,
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('s')),
                    RequestEvents::SaveHistory,
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('t')),
                    RequestEvents::ResetHistory,
                ),
                (
                    KeyEvent::new(KeyCode::Char('1')),
                    RequestEvents::LoadHistory1,
                ),
                (
                    KeyEvent::new(KeyCode::Char('2')),
                    RequestEvents::LoadHistory2,
                ),
                (
                    KeyEvent::new(KeyCode::Char('3')),
                    RequestEvents::LoadHistory3,
                ),
                (
                    KeyEvent::new(KeyCode::Char('4')),
                    RequestEvents::LoadHistory4,
                ),
                (
                    KeyEvent::new(KeyCode::Char('5')),
                    RequestEvents::LoadHistory5,
                ),
                (
                    KeyEvent::new(KeyCode::Char('+')),
                    RequestEvents::IncreaseSize,
                ),
                (
                    KeyEvent::new(KeyCode::Char('-')),
                    RequestEvents::DecreaseSize,
                ),
                (
                    KeyEvent::alt(KeyCode::Char('s')),
                    RequestEvents::ToggleMainSplit,
                ),
            ]);

            if ctx.messages.borrow().config.ai.is_some() {
                map.push((
                    KeyEvent::ctrl(KeyCode::Char('g')),
                    RequestEvents::FillWithAi,
                ));
            }

            // Only client- and bidirectional-streaming methods can close an outbound stream.
            if ctx.messages.borrow().is_client_streaming() {
                map.push((
                    KeyEvent::ctrl(KeyCode::Char('d')),
                    RequestEvents::FinishStream,
                ));
            }
        }
        keymap::shortcuts(map)
    }

    fn pass_through_key_events<B: Backend>(
        event: &KeyEvent,
        ctx: &mut Self::Context,
        terminal: &mut Terminal<B>,
    ) {
        let request = &mut ctx.messages.borrow_mut().request.editor;
        request.on_key(event.clone().into(), terminal);
        ctx.disable_root_events = !request.accepts_shortcuts();
    }

    fn pass_through_mouse_events(event: &MouseEvent, ctx: &mut Self::Context) {
        // Forward the mouse event to the request editor
        let editor = &mut ctx.messages.borrow_mut().request.editor;
        editor.on_mouse(*event);
        ctx.disable_root_events = !editor.accepts_shortcuts();
    }

    fn pass_through_paste_events(text: String, ctx: &mut Self::Context) {
        let editor = &mut ctx.messages.borrow_mut().request.editor;
        editor.on_paste(text);
    }
}

impl HelpGroup for RequestEvents {
    fn help_group(&self) -> &'static str {
        match self {
            Self::PrevTab | Self::GoToResponse => help::NAVIGATION,
            Self::MakeRequest
            | Self::AbortRequest
            | Self::FinishStream
            | Self::FormatMessage
            | Self::FillWithAi => help::REQUEST,
            Self::CopyRequest | Self::CopyAsGrpCurl | Self::CopyAsWiremanCall => help::COPY,
            Self::SaveHistory
            | Self::ResetHistory
            | Self::LoadHistory1
            | Self::LoadHistory2
            | Self::LoadHistory3
            | Self::LoadHistory4
            | Self::LoadHistory5 => help::SAVED_REQUESTS,
            Self::IncreaseSize | Self::DecreaseSize | Self::ToggleMainSplit => help::LAYOUT,
        }
    }
}
