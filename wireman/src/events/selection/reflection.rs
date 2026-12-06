use crate::keymap;
use crate::widgets::help::{self, HelpGroup};
use crate::{
    events::ServicesSelectionEventsHandler,
    model::{headers::HeadersTab, selection::SelectionMode},
};
use ratatui::backend::Backend;
use ratatui::Terminal;
use wireman_event_handler::{EventHandler, KeyCode, KeyEvent};

use crate::{
    context::AppContext,
    events::headers::{HeadersEventHandler, HeadersEvents},
};

use super::services::ServicesSelectionEvents;

pub enum ReflectionDialogEvents {
    Headers(HeadersEvents),
    Selection(ServicesSelectionEvents),
    Reflection(ReflectionEvents),
}

impl std::fmt::Display for ReflectionDialogEvents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Headers(events) => events.fmt(f),
            Self::Selection(events) => events.fmt(f),
            Self::Reflection(events) => events.fmt(f),
        }
    }
}

impl HelpGroup for ReflectionDialogEvents {
    fn help_group(&self) -> &'static str {
        match self {
            Self::Headers(events) => events.help_group(),
            Self::Selection(events) => events.help_group(),
            Self::Reflection(_) => help::REQUEST,
        }
    }
}

pub enum ReflectionEvents {
    CloseDialog,
    ReflectServer,
}

impl std::fmt::Display for ReflectionEvents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let display_str = match self {
            ReflectionEvents::ReflectServer => "Reflect server",
            ReflectionEvents::CloseDialog => "Close dialog",
        };
        write!(f, "{display_str}")
    }
}

pub struct ReflectionDialogEventHandler;

impl EventHandler for ReflectionDialogEventHandler {
    type Context = AppContext;

    type Event = ReflectionDialogEvents;

    fn handle_event(event: &ReflectionDialogEvents, ctx: &mut Self::Context) {
        match event {
            ReflectionDialogEvents::Headers(event) => HeadersEventHandler::handle_event(event, ctx),
            ReflectionDialogEvents::Selection(event) => {
                ServicesSelectionEventsHandler::handle_event(event, ctx);
            }
            ReflectionDialogEvents::Reflection(events) => match events {
                ReflectionEvents::ReflectServer => {
                    ctx.reflection.borrow_mut().dispatch_reflection();
                }
                ReflectionEvents::CloseDialog => {
                    ctx.reflection
                        .borrow()
                        .selection
                        .borrow_mut()
                        .selection_mode = SelectionMode::File;
                }
            },
        }
    }

    fn key_event_mappings(ctx: &Self::Context) -> Vec<(KeyEvent, ReflectionDialogEvents)> {
        let headers = ctx.headers.borrow();
        let disabled_root_events = headers.disabled_root_events();
        let selected_tab = ctx.headers.borrow().tab.clone();
        let mut map = Vec::new();
        if !disabled_root_events {
            map.extend([
                (
                    KeyEvent::new(KeyCode::Esc),
                    ReflectionDialogEvents::Reflection(ReflectionEvents::CloseDialog),
                ),
                (
                    KeyEvent::new(KeyCode::Enter),
                    ReflectionDialogEvents::Reflection(ReflectionEvents::ReflectServer),
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('r')),
                    ReflectionDialogEvents::Selection(
                        ServicesSelectionEvents::UntoggleReflectionMode,
                    ),
                ),
            ]);
        }
        if !disabled_root_events && selected_tab == HeadersTab::Addr
            || selected_tab == HeadersTab::None
        {
            map.extend([
                (
                    KeyEvent::new(KeyCode::Down),
                    ReflectionDialogEvents::Headers(HeadersEvents::NextRow),
                ),
                (
                    KeyEvent::new(KeyCode::Char('j')),
                    ReflectionDialogEvents::Headers(HeadersEvents::NextRow),
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('n')),
                    ReflectionDialogEvents::Headers(HeadersEvents::NextRow),
                ),
            ]);
        }
        if !disabled_root_events && selected_tab == HeadersTab::Auth {
            map.extend([
                (
                    KeyEvent::new(KeyCode::Up),
                    ReflectionDialogEvents::Headers(HeadersEvents::PrevRow),
                ),
                (
                    KeyEvent::new(KeyCode::Char('k')),
                    ReflectionDialogEvents::Headers(HeadersEvents::PrevRow),
                ),
                (
                    KeyEvent::ctrl(KeyCode::Char('p')),
                    ReflectionDialogEvents::Headers(HeadersEvents::PrevRow),
                ),
                (
                    KeyEvent::shift(KeyCode::Char('L')),
                    ReflectionDialogEvents::Headers(HeadersEvents::NextAuth),
                ),
                (
                    KeyEvent::shift(KeyCode::Char('H')),
                    ReflectionDialogEvents::Headers(HeadersEvents::PrevAuth),
                ),
            ]);
        }

        keymap::shortcuts(map)
    }

    fn pass_through_key_events<B: Backend>(
        key_event: &KeyEvent,
        ctx: &mut Self::Context,
        terminal: &mut Terminal<B>,
    ) {
        let tab = ctx.headers.borrow().tab.clone();
        match tab {
            HeadersTab::Addr => {
                let input = &mut ctx.headers.borrow_mut().addr;
                input.on_key(key_event.clone().into(), terminal);
                ctx.disable_root_events = !input.accepts_shortcuts();
            }
            HeadersTab::Auth => {
                let mut headers = ctx.headers.borrow_mut();
                let input = headers.auth.selected_editor_mut();
                input.on_key(key_event.clone().into(), terminal);
                ctx.disable_root_events = !input.accepts_shortcuts();
            }
            HeadersTab::Meta | HeadersTab::None => (),
        }
    }
}
