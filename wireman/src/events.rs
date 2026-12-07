pub(crate) mod configuration;
pub(crate) mod headers;
pub(crate) mod messages;
pub(crate) mod selection;
use luna_grpc::Schema;
use std::fmt::Display;
use std::pin::Pin;

use crate::app::App;
use crate::context::{AppContext, HelpContext, MessagesTab, SelectionTab, Tab};
use crate::keymap;
use crate::model::messages::{call, RequestResult};
use crate::model::selection::SelectionMode;
use crate::widgets::help::HelpGroup;
use crate::widgets::info::Info;
use configuration::ConfigurationEventHandler;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use futures::{Stream, StreamExt};
pub(crate) use selection::methods::MethodsSelectionEventsHandler;
pub(crate) use selection::methods_search::MethodsSearchEventsHandler;
use selection::reflection::ReflectionDialogEventHandler;
pub(crate) use selection::services::ServicesSelectionEventsHandler;
pub(crate) use selection::services_search::ServicesSearchEventsHandler;
use tokio::sync::mpsc::{self, Receiver, Sender};
use wireman_config::config::Keymap;
use wireman_event_handler::EventHandler;
use wireman_logger::Logger;

use self::headers::HeadersEventHandler;
use self::messages::request::RequestEventHandler;
use self::messages::response::ResponseEventHandler;

pub(crate) enum InternalStreamData {
    Request(RequestResult),
    Reflection(Result<Schema, String>),
    Ai(Result<String, String>),
    Done,
}

pub(crate) struct InternalStream {
    pub(crate) sx: Sender<InternalStreamData>,
    pub(crate) rx: Receiver<InternalStreamData>,
}

impl InternalStream {
    pub(crate) fn new() -> Self {
        let (sx, rx) = mpsc::channel::<InternalStreamData>(10);
        Self { sx, rx }
    }
}

fn help_key() -> KeyCode {
    match keymap::get() {
        Keymap::Vim => KeyCode::Char('?'),
        Keymap::Emacs => KeyCode::F(1),
    }
}

/// Forwards every item of a stream to the internal channel, then signals completion.
async fn drain_to(
    mut stream: Pin<Box<dyn Stream<Item = RequestResult> + Send>>,
    sx: &Sender<InternalStreamData>,
) {
    while let Some(resp) = stream.next().await {
        let _ = sx.send(InternalStreamData::Request(resp)).await;
    }
    let _ = sx.send(InternalStreamData::Done).await;
}

impl App {
    #[allow(clippy::too_many_lines)]
    pub(crate) fn handle_crossterm_key_event(&mut self, event: KeyEvent) {
        let sx1 = self.internal_stream.sx.clone();
        let sx2 = self.internal_stream.sx.clone();
        let sx3 = self.internal_stream.sx.clone();
        match event.code {
            KeyCode::Char('c') if event.modifiers == KeyModifiers::CONTROL => {
                self.should_quit = true;
            }
            _ if self.ctx.splash().is_some() => self.ctx.splash_since = None,
            _ => {
                // Help modal dialog key events.
                if let Some(info) = &mut self.ctx.info {
                    let ctrl = event.modifiers == KeyModifiers::CONTROL;
                    match event.code {
                        KeyCode::Esc | KeyCode::F(2) => self.ctx.info = None,
                        KeyCode::Down | KeyCode::Char('j') => info.scroll += 1,
                        KeyCode::Char('n') if ctrl => info.scroll += 1,
                        KeyCode::Up | KeyCode::Char('k') => {
                            info.scroll = info.scroll.saturating_sub(1)
                        }
                        KeyCode::Char('p') if ctrl => info.scroll = info.scroll.saturating_sub(1),
                        _ => (),
                    }
                    return;
                }

                if event.code == KeyCode::F(2) && self.ctx.help.is_none() {
                    self.ctx.info = self.current_info();
                    return;
                }

                if let Some(help) = &mut self.ctx.help {
                    let ctrl = event.modifiers == KeyModifiers::CONTROL;
                    match event.code {
                        code if code == KeyCode::Esc || code == help_key() => {
                            self.ctx.help = None;
                        }
                        KeyCode::Down | KeyCode::Char('j') => help.scroll += 1,
                        KeyCode::Char('n') if ctrl => help.scroll += 1,
                        KeyCode::Up | KeyCode::Char('k') => {
                            help.scroll = help.scroll.saturating_sub(1);
                        }
                        KeyCode::Char('p') if ctrl => help.scroll = help.scroll.saturating_sub(1),
                        _ => (),
                    }
                    return;
                }
                // Configuration dialog key events
                if self.ctx.configuration.borrow().toggled() {
                    let can_exit = self
                        .ctx
                        .configuration
                        .borrow()
                        .editor
                        .as_ref()
                        .map(|e| e.accepts_shortcuts())
                        .unwrap_or(true);

                    match event.code {
                        KeyCode::Esc if can_exit => {
                            self.ctx.configuration.borrow_mut().toggle();
                        }
                        _ => ConfigurationEventHandler::handle_key_event(
                            &mut self.ctx,
                            event,
                            &mut self.term,
                        ),
                    }
                    return;
                }

                // Route specific key event.
                match self.ctx.tab {
                    Tab::Selection => match self.ctx.selection_tab {
                        SelectionTab::Services | SelectionTab::Methods
                            if self.ctx.selection.borrow().selection_mode.clone()
                                == SelectionMode::ReflectionDialog =>
                        {
                            ReflectionDialogEventHandler::handle_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                            if event.code == help_key() && !self.ctx.disable_root_events {
                                Self::toggle_help(&mut self.ctx, ReflectionDialogEventHandler);
                            }
                        }
                        SelectionTab::Services => {
                            ServicesSelectionEventsHandler::handle_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                            if event.code == help_key() && !self.ctx.disable_root_events {
                                Self::toggle_help(&mut self.ctx, ServicesSelectionEventsHandler);
                            }
                        }
                        SelectionTab::Methods => {
                            MethodsSelectionEventsHandler::handle_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                            if event.code == help_key() && !self.ctx.disable_root_events {
                                Self::toggle_help(&mut self.ctx, MethodsSelectionEventsHandler);
                            }
                        }
                        SelectionTab::SearchServices => {
                            ServicesSearchEventsHandler::handle_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                        }
                        SelectionTab::SearchMethods => {
                            MethodsSearchEventsHandler::handle_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                        }
                    },
                    Tab::Headers => {
                        HeadersEventHandler::handle_key_event(&mut self.ctx, event, &mut self.term);
                        if event.code == help_key() && !self.ctx.disable_root_events {
                            Self::toggle_help(&mut self.ctx, HeadersEventHandler);
                        }
                    }
                    Tab::Messages => match self.ctx.messages_tab {
                        MessagesTab::Request if self.ctx.messages.borrow().ai.dialog.is_some() => {
                            messages::ai::handle_dialog_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                        }
                        MessagesTab::Request if self.ctx.messages.borrow().ai.is_running() => {
                            if event.code == KeyCode::Esc {
                                self.ctx.messages.borrow_mut().ai.stop();
                            }
                        }
                        MessagesTab::Request => {
                            RequestEventHandler::handle_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                            if event.code == help_key() && !self.ctx.disable_root_events {
                                Self::toggle_help(&mut self.ctx, RequestEventHandler);
                            }
                        }
                        MessagesTab::Response => {
                            ResponseEventHandler::handle_key_event(
                                &mut self.ctx,
                                event,
                                &mut self.term,
                            );
                            if event.code == help_key() && !self.ctx.disable_root_events {
                                Self::toggle_help(&mut self.ctx, ResponseEventHandler);
                            }
                        }
                    },
                }
            }
        }

        // Dispatch a grpc request event in a separate thread.
        if self.ctx.messages.borrow().dispatch {
            let mut messages_model = self.ctx.messages.borrow_mut();
            let client = messages_model.client();
            messages_model.dispatch = false;
            match (messages_model.get_request(), client) {
                (Ok(head), Ok(client)) => {
                    // Client- and bidi-streaming open an interactive session:
                    // the head is the first message, the rest are fed via the
                    // returned receiver as the user sends them.
                    let rx = if head.method().is_client_streaming() {
                        let rx = messages_model.open_stream();
                        messages_model.push_stream_message(head.clone());
                        Some(rx)
                    } else {
                        None
                    };

                    let handler = tokio::spawn(async move {
                        let stream = call(client, head, rx).await;
                        drain_to(stream, &sx1).await;
                    });
                    messages_model.handler = Some(handler);
                }
                (Err(err), _) | (_, Err(err)) => {
                    messages_model.waiting_since = None;
                    messages_model.response.set_text(&err.string());
                    messages_model.response.set_error(err);
                }
            }
        }

        // Ask the AI command in a separate thread.
        let ai_input = self.ctx.messages.borrow_mut().ai.dispatch.take();
        if let Some(input) = ai_input {
            self.ctx.messages.borrow_mut().fill_with_ai(&input, sx3);
        }

        // Dispatch a server reflection event in a separate thread.
        if self.ctx.reflection.borrow().dispatch_reflection {
            self.ctx.reflection.borrow_mut().handle_reflection(sx2);
        }
    }

    pub(crate) fn handle_crossterm_mouse_event(&mut self, event: MouseEvent) {
        if let Some(info) = &mut self.ctx.info {
            match event.kind {
                MouseEventKind::ScrollDown => info.scroll += 1,
                MouseEventKind::ScrollUp => info.scroll = info.scroll.saturating_sub(1),
                _ => {}
            }
            return;
        }

        if let Some(help) = &mut self.ctx.help {
            match event.kind {
                MouseEventKind::ScrollDown => help.scroll += 1,
                MouseEventKind::ScrollUp => help.scroll = help.scroll.saturating_sub(1),
                _ => {}
            }
            return;
        }

        if self.ctx.configuration.borrow().toggled() {
            ConfigurationEventHandler::handle_mouse_event(&mut self.ctx, event);
            return;
        }

        let messages = self.ctx.messages.borrow();
        if messages.ai.dialog.is_some() || messages.ai.is_running() {
            return;
        }
        drop(messages);

        // Handle navbar tab area click to switch pages (only on left mouse down)
        if let MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            ..
        } = event
        {
            let pos = ratatui::prelude::Position { x: column, y: row };
            if let Some(areas) = self.ctx.ui.borrow().navbar_tabs {
                if areas[0].contains(pos) {
                    self.ctx.tab = Tab::Selection;
                } else if areas[1].contains(pos) {
                    self.ctx.tab = Tab::Headers;
                } else if areas[2].contains(pos) {
                    self.ctx.tab = Tab::Messages;
                }
            }

            if let Some(areas) = self.ctx.ui.borrow().history_tabs {
                for (i, area) in areas.iter().enumerate() {
                    if area.contains(pos) {
                        let save_spot = i + 1; // Save spots are 1-indexed
                        self.ctx.history.borrow_mut().select(save_spot);
                        // Load the history for the selected save spot
                        self.ctx
                            .history
                            .borrow()
                            .load(&mut self.ctx.messages.borrow_mut());
                        return;
                    }
                }
            }
        }

        match self.ctx.tab {
            Tab::Selection => {
                ServicesSelectionEventsHandler::handle_mouse_event(&mut self.ctx, event);
                MethodsSelectionEventsHandler::handle_mouse_event(&mut self.ctx, event);
            }
            Tab::Headers => {
                if let MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    ..
                } = event
                {
                    HeadersEventHandler::handle_mouse_event(&mut self.ctx, event);
                }
            }
            Tab::Messages => {
                // Hit-test: switch tabs on click in request/response areas
                if let MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column,
                    row,
                    ..
                } = event
                {
                    let pos = ratatui::prelude::Position { x: column, y: row };
                    let model_ref = self.ctx.messages.borrow();
                    if model_ref
                        .request
                        .ai_button
                        .is_some_and(|area| area.contains(pos))
                    {
                        drop(model_ref);
                        self.ctx.messages_tab = MessagesTab::Request;
                        self.ctx.messages.borrow_mut().ai.open_dialog();
                        return;
                    }
                    if let Some(area) = model_ref.request.content_area {
                        if area.contains(pos) && self.ctx.messages_tab != MessagesTab::Request {
                            drop(model_ref);
                            self.ctx.messages_tab = MessagesTab::Request;
                            return;
                        }
                    }
                    if let Some(area) = model_ref.response.content_area {
                        if area.contains(pos) && self.ctx.messages_tab != MessagesTab::Response {
                            drop(model_ref);
                            self.ctx.messages_tab = MessagesTab::Response;
                            return;
                        }
                    }
                    drop(model_ref);
                }

                match self.ctx.messages_tab {
                    MessagesTab::Request => {
                        RequestEventHandler::handle_mouse_event(&mut self.ctx, event);
                    }
                    MessagesTab::Response => {
                        ResponseEventHandler::handle_mouse_event(&mut self.ctx, event);
                    }
                };
            }
        };
    }

    pub(crate) fn handle_crossterm_paste_event(&mut self, text: String) {
        if self.ctx.configuration.borrow().toggled() {
            ConfigurationEventHandler::handle_paste_event(&mut self.ctx, text);
            return;
        }

        match self.ctx.tab {
            Tab::Messages => {
                match self.ctx.messages_tab {
                    MessagesTab::Request => {
                        let mut messages = self.ctx.messages.borrow_mut();
                        if let Some(dialog) = &mut messages.ai.dialog {
                            dialog.on_paste(text.replace(['\r', '\n'], " "));
                        } else if !messages.ai.is_running() {
                            drop(messages);
                            RequestEventHandler::handle_paste_event(&mut self.ctx, text);
                        }
                    }
                    MessagesTab::Response => {
                        ResponseEventHandler::handle_paste_event(&mut self.ctx, text);
                    }
                };
            }
            Tab::Headers => {
                HeadersEventHandler::handle_paste_event(&mut self.ctx, text);
            }
            Tab::Selection => {}
        }
    }

    pub(crate) fn handle_internal_event(&mut self, data: &InternalStreamData) {
        match data {
            InternalStreamData::Request(resp) => {
                let mut messages = self.ctx.messages.borrow_mut();
                match resp {
                    RequestResult::Headers(headers) => {
                        messages.response.set_headers(headers.clone())
                    }
                    RequestResult::Trailers(trailers) => {
                        messages.response.set_trailers(trailers.clone());
                    }
                    RequestResult::Data(_) | RequestResult::Error(_) => {
                        messages.finish_waiting();
                        let append = messages.response_count > 0;
                        resp.set(&mut messages.response.editor, append);
                        messages.response_count += 1;
                    }
                }
            }
            InternalStreamData::Reflection(desc) => match desc {
                Ok(desc) => {
                    let d = desc.clone();
                    self.ctx.selection.borrow_mut().update_descriptor(d);
                    self.ctx.reflection.borrow_mut().error = None;
                    self.ctx.selection.borrow_mut().selection_mode = SelectionMode::Reflection;
                }
                Err(err) => {
                    self.ctx.reflection.borrow_mut().error = Some(err.clone());
                    Logger::critical(err);
                }
            },
            InternalStreamData::Ai(result) => {
                let mut messages = self.ctx.messages.borrow_mut();
                if !messages.ai.is_running() {
                    return;
                }

                let filled = messages.finish_ai(result);
                drop(messages);
                if filled {
                    self.ctx.notify(keymap::hint(
                        "Request filled · u to undo",
                        "Request filled · C-u to undo",
                    ));
                }
            }
            InternalStreamData::Done => {
                let mut messages = self.ctx.messages.borrow_mut();
                messages.handler = None;
                messages.finish_waiting();
                messages.clear_stream_session();
            }
        }
    }

    /// Returns the info of the method being worked on, or of the highlighted
    /// service on the methods page.
    fn current_info(&self) -> Option<Info> {
        if self.ctx.tab == Tab::Selection {
            let selection = self.ctx.selection.borrow();
            let method = selection.selected_method();
            return selection
                .selected_service()
                .map(|service| Info::new(&service, method.as_ref()));
        }

        let method = self.ctx.messages.borrow().selected_method.clone()?;
        Some(Info::new(method.parent_service(), Some(&method)))
    }

    fn toggle_help<E>(ctx: &mut AppContext, _: E)
    where
        E: EventHandler<Context = AppContext>,
        E::Event: Display + HelpGroup,
    {
        let mut groups: Vec<(&'static str, Vec<(String, String)>)> = Vec::new();
        for (key, event) in E::key_event_mappings(ctx) {
            let group = event.help_group();
            let index = match groups.iter().position(|(name, _)| *name == group) {
                Some(index) => index,
                None => {
                    groups.push((group, Vec::new()));
                    groups.len() - 1
                }
            };

            let description = event.to_string();
            let entries = &mut groups[index].1;
            match entries.iter_mut().find(|(_, known)| *known == description) {
                Some((keys, _)) => {
                    keys.push_str(", ");
                    keys.push_str(&key.to_string());
                }
                None => entries.push((key.to_string(), description)),
            }
        }
        ctx.help = Some(HelpContext::new(groups));
    }
}
