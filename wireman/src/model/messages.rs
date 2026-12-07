#![allow(clippy::module_name_repetitions)]
use super::{ai::AiModel, headers::HeadersModel, history::HistoryModel};
use crate::events::InternalStreamData;
use crate::features::{ai, grpcurl, placeholders, wireman_call};
use crate::widgets::editor::{
    error_chain, pretty_format_json, yank_to_clipboard, ErrorKind, TextEditor,
};
use edtui::Index2;
use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use futures::{self, Stream, StreamExt};
use http::Uri;
use luna_grpc::{
    describe, Client, Message, Metadata, MethodDescriptor, Request, ResponsePart, TlsConfig,
};
use ratatui::prelude::Rect;
use std::{
    cell::RefCell,
    collections::HashMap,
    pin::Pin,
    rc::Rc,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::Sender;
use tokio::task::JoinHandle;
use wireman_config::Config;

/// Map from Method to request/response message
type MessagesCache = HashMap<String, (String, String)>;

pub struct MessagesModel {
    /// The request editor model
    pub request: RequestModel,

    /// The response text model
    pub response: ResponseModel,

    /// Cache previous request/response
    cache: MessagesCache,

    // The id/name of the currently active cache key
    loaded_cache_id: String,

    /// The currently selected method
    pub(crate) selected_method: Option<MethodDescriptor>,

    /// A reference to the headers model
    pub headers: Rc<RefCell<HeadersModel>>,

    /// The config for the TLS settings and the grpcurl includes
    pub(crate) config: Config,

    /// The model for the request history.
    pub history: Rc<RefCell<HistoryModel>>,

    /// Whether a grpc request should be dispatched
    pub dispatch: bool,

    /// The task handler of the grpc request. Is None
    /// if no request is dispatched.
    pub handler: Option<JoinHandle<()>>,

    /// Sender for the outbound message stream of an open client- or bidirectional-streaming call.
    /// `None` when no stream session is active.
    pub stream_tx: Option<UnboundedSender<Request>>,

    /// Number of messages sent on the current client-side stream.
    pub stream_count: usize,

    /// When the request was sent, while it waits for its first response.
    pub waiting_since: Option<Instant>,

    /// How long the last request took until its first response.
    pub elapsed: Option<Duration>,

    /// Number of responses received for the current request.
    pub response_count: usize,

    pub ai: AiModel,
}

impl Default for MessagesModel {
    fn default() -> Self {
        Self::new(
            &Config::default(),
            Rc::new(RefCell::new(HeadersModel::default())),
            Rc::new(RefCell::new(HistoryModel::default())),
        )
    }
}

impl MessagesModel {
    /// Instantiates a request and response model and returns
    /// the common messages model.
    pub fn new(
        config: &Config,
        headers: Rc<RefCell<HeadersModel>>,
        history: Rc<RefCell<HistoryModel>>,
    ) -> Self {
        let request = RequestModel::new();
        let response = ResponseModel::new();
        Self {
            request,
            response,
            cache: HashMap::new(),
            loaded_cache_id: String::new(),
            selected_method: None,
            headers,
            config: config.clone(),
            history,
            dispatch: false,
            handler: None,
            stream_tx: None,
            stream_count: 0,
            waiting_since: None,
            elapsed: None,
            response_count: 0,
            ai: AiModel::default(),
        }
    }

    /// Calls [`load_request_template`]. Does not load the proto message
    /// if the editor has already text in it
    pub fn load_method(&mut self, method: &MethodDescriptor) {
        // Change editor
        let id = method.name();
        if id != self.loaded_cache_id {
            self.change_method(id);
        }
        // Mark method as selected
        self.selected_method = Some(method.clone());
        // Load the request message
        let history = self.history.borrow().clone();
        let request_from_history = history.load(self);
        if self.request.editor.is_empty() && request_from_history.is_none() {
            self.request.load_template(method);
        }
        // Clear the error state
        self.request.editor.set_error(None);
    }

    /// Clear the loaded method
    pub fn clear_method(&mut self) {
        self.selected_method = None;
        self.loaded_cache_id.clear();
        self.request.editor.clear();
        self.response.editor.clear();
    }

    /// Dump text into the no method buffer
    pub fn set_no_method_error(&mut self) {
        self.change_method("NO_METHOD_CACHE_ID");
        self.request.set_text("Go back and select a method.");
    }

    /// Change method. Check if the response and request are in cache.
    /// Generate a new cache entry if the method has not been visited.
    fn change_method(&mut self, id: &str) {
        // Save the current editor
        let current_id = self.loaded_cache_id.clone();
        if let Some(value) = self.cache.get_mut(&current_id) {
            *value = (
                self.request.editor.get_text_raw(),
                self.response.editor.get_text_raw(),
            );
        }

        // Create a new cache entry if there is none for the given key
        if !self.cache.contains_key(id) {
            self.cache
                .insert(id.to_string(), (String::new(), String::new()));
        }

        // set the active editor
        self.loaded_cache_id = id.to_string();
        self.elapsed = None;
        self.ai.stop();
        self.response.clear_metadata();
        let (req, resp) = self.cache[id].clone();
        self.request.editor.set_text_raw(&req);
        self.response.editor.set_text_raw(&resp);
    }

    /// Marks a request to be dispatched on the next frame, or sends the next
    /// message when a client-side stream is already open.
    pub fn start_request(&mut self) {
        if self.stream_tx.is_some() {
            self.send_stream_message();
            return;
        }
        self.dispatch = true;
        self.elapsed = None;
        self.response_count = 0;
        self.response.clear_metadata();
        if !self.is_client_streaming() {
            self.waiting_since = Some(Instant::now());
        }
        self.response.editor.set_text_raw("");
        self.response.editor.set_error(None);
    }

    /// Stops waiting and remembers how long the request took.
    pub fn finish_waiting(&mut self) {
        if let Some(waiting_since) = self.waiting_since.take() {
            self.elapsed = Some(waiting_since.elapsed());
        }
    }

    /// This method should be called to abort a grpc request.
    pub fn abort_request(&mut self) {
        self.clear_stream_session();
        self.waiting_since = None;
        if let Some(handler) = self.handler.take() {
            handler.abort();
            self.response.editor.set_text_raw("User cancelled");
            self.response.editor.set_error(None);
        }
    }

    /// Whether the selected method streams messages from the client.
    pub fn is_client_streaming(&self) -> bool {
        self.selected_method
            .as_ref()
            .is_some_and(MethodDescriptor::is_client_streaming)
    }

    /// Opens a client-side stream and returns the receiver feeding the
    /// outbound messages.
    pub fn open_stream(&mut self) -> UnboundedReceiver<Request> {
        let (tx, rx) = mpsc::unbounded();
        self.stream_tx = Some(tx);
        self.stream_count = 0;
        rx
    }

    /// Pushes a message onto the open stream and updates the status.
    pub fn push_stream_message(&mut self, req: Request) {
        let Some(tx) = &self.stream_tx else { return };
        if tx.unbounded_send(req).is_err() {
            self.stream_tx = None;
            return;
        }
        self.stream_count += 1;
        self.set_stream_status();
    }

    /// Finishes an open stream (half-close), prompting the server response.
    pub fn finish_stream(&mut self) {
        if self.stream_tx.take().is_some() && !self.is_bidi_streaming() {
            self.waiting_since = Some(Instant::now());
            self.response.editor.set_text_raw("");
            self.response.editor.set_error(None);
        }
    }

    /// Clears client-side stream session state.
    pub fn clear_stream_session(&mut self) {
        self.stream_tx = None;
        self.stream_count = 0;
    }

    /// Sends the current editor content as the next stream message.
    fn send_stream_message(&mut self) {
        match self.get_request() {
            Ok(req) => self.push_stream_message(req),
            Err(err) => {
                self.response.editor.set_error(Some(err.clone()));
                self.response.editor.set_text_raw(&err.string());
            }
        }
    }

    /// Shows the send count for client-streaming. Bidirectional streams render
    /// live responses instead.
    fn set_stream_status(&mut self) {
        if self.is_bidi_streaming() {
            return;
        }
        let text = format!(
            "Streaming: {} message(s) sent\nEnter: send  Ctrl+d: finish  Esc: cancel",
            self.stream_count
        );
        self.response.editor.set_error(None);
        self.response.editor.set_text_raw(&text);
    }

    fn is_bidi_streaming(&self) -> bool {
        self.selected_method
            .as_ref()
            .is_some_and(|m| m.is_client_streaming() && m.is_server_streaming())
    }

    // Builds the request message from the editor, including metadata.
    // For streaming methods this is the first ("head") message.
    pub fn get_request(&mut self) -> Result<Request, ErrorKind> {
        let Some(method) = self.selected_method.clone() else {
            let err = ErrorKind::default_error("Select a method!");
            self.response.editor.set_error(Some(err.clone()));
            self.response.editor.set_text_raw(&err.string());
            return Err(ErrorKind::default_error("No method selected"));
        };
        let json = placeholders::fill(&self.request.editor.get_text_raw());
        let mut req = Request::from_json(method, &json)?;

        let headers = self.headers.borrow();
        for (key, val) in headers.headers_expanded() {
            if !key.is_empty() {
                let _ = req.insert_metadata(&key, &val);
            }
        }

        Ok(req)
    }

    pub fn apply_template(&mut self) {
        if let Some(method) = &self.selected_method {
            self.request.load_template(method);
        }
    }

    /// Yanks the request message.
    pub fn yank_request(&mut self) {
        if self.selected_method.is_some() {
            let message = self.request.editor.get_text_raw();
            yank_to_clipboard(&message);
        }
    }

    /// Yanks the response message.
    pub fn yank_response(&mut self) {
        if self.selected_method.is_some() {
            let message = self.response.visible_editor().get_text_raw();
            yank_to_clipboard(&message);
        }
    }

    /// Yanks the request message in grpcurl format
    pub fn yank_grpcurl(&mut self) {
        if let Some(method) = &self.selected_method {
            let address = self.headers.borrow().address();
            let message = placeholders::fill(&self.request.editor.get_text_raw());
            let header = self.headers.borrow().headers();

            if let Ok(uri) = Uri::try_from(address) {
                let text = grpcurl(&self.config.includes, uri, &message, method, &header);
                yank_to_clipboard(&text);
            }
        }
    }

    /// Yanks the request message as a `wireman call` command.
    pub fn yank_wireman_call(&mut self) {
        if let Some(method) = &self.selected_method {
            let address = self.headers.borrow().address();
            let message = self.request.editor.get_text_raw();
            let headers = self.headers.borrow().headers();

            yank_to_clipboard(&wireman_call(method, &message, &headers, &address));
        }
    }

    /// Returns a client for the server address with the TLS settings of the config.
    pub fn client(&self) -> Result<Client, ErrorKind> {
        let tls = &self.config.tls;
        let tls = TlsConfig::from_settings(tls.use_native, tls.custom_cert.clone())?;
        let address = self.headers.borrow().address();
        Ok(Client::new(&address, tls)?)
    }

    pub fn fill_with_ai(&mut self, input: &str, sender: Sender<InternalStreamData>) {
        let (Some(method), Some(config)) = (&self.selected_method, &self.config.ai) else {
            return;
        };

        let address = self.headers.borrow().address();
        let request = self.request.editor.get_text_raw();
        let instructions = config.instructions.as_deref();
        let prompt = ai::prompt(method, &address, instructions, &request, input);

        self.ai.start(config, prompt, sender);
    }

    /// Returns whether the request was filled.
    pub fn finish_ai(&mut self, result: &Result<String, String>) -> bool {
        self.ai.stop();
        let json = result.clone().and_then(|answer| {
            self.check_ai_answer(&answer)
                .map_err(|err| format!("The answer is not a valid request: {err}"))
        });

        match json {
            Ok(json) => {
                self.request.editor.state.capture();
                self.request.editor.set_text_raw(&json);
                self.request.editor.set_error(None);
                true
            }
            Err(message) => {
                let error = ErrorKind {
                    kind: String::from("AI fill failed"),
                    msg: message,
                };
                self.response.set_text(&error.string());
                self.response.set_error(error);
                false
            }
        }
    }

    fn check_ai_answer(&self, answer: &str) -> Result<String, String> {
        let method = self.selected_method.clone().ok_or("No method selected")?;
        let json = ai::extract_json(answer).ok_or("The answer contains no JSON")?;

        Request::from_json(method, json).map_err(|err| error_chain(&err))?;
        pretty_format_json(json).map_err(|err| err.msg)
    }

    pub fn handle_history_reload(&mut self, index: usize) {
        self.history.borrow_mut().select(index);
        self.request.editor.state.capture();

        let history = self.history.clone();
        let _ = history.borrow_mut().load(self);
    }
}

/// Calls the `gRPC` method of the request and maps its responses to request results.
pub(crate) async fn call(
    client: Client,
    head: Request,
    messages: Option<UnboundedReceiver<Request>>,
) -> Pin<Box<dyn Stream<Item = RequestResult> + Send>> {
    // Without an open stream session there are no further messages to send.
    let messages = futures::stream::iter(messages).flatten();
    let responses = client.call(head, messages).await;

    responses
        .map(|response| match response {
            Ok(ResponsePart::Message(message)) => unmarshal_message(&message),
            Ok(ResponsePart::Headers(headers)) => RequestResult::Headers(headers),
            Ok(ResponsePart::Trailers(trailers)) => RequestResult::Trailers(trailers),
            Err(err) => RequestResult::error(err.into()),
        })
        .boxed()
}

#[derive(Clone)]
pub enum RequestResult {
    Data(String),
    Error(ErrorKind),
    Headers(Metadata),
    Trailers(Metadata),
}
unsafe impl Send for RequestResult {}

impl RequestResult {
    pub fn data(data: String) -> Self {
        Self::Data(data)
    }

    pub fn error(error: ErrorKind) -> Self {
        Self::Error(error)
    }

    pub fn set(&self, editor: &mut TextEditor, append: bool) {
        let (text, error) = match self {
            Self::Data(data) => (data.clone(), None),
            Self::Error(error) => (error.string(), Some(error.clone())),
            Self::Headers(_) | Self::Trailers(_) => return,
        };
        editor.set_error(error);

        if append {
            editor.set_text_raw(&format!("{}\n\n{text}", editor.get_text_raw()));
            let last_row = editor.state.lines.len().saturating_sub(1);
            editor.state.cursor = Index2::new(last_row, 0);
        } else {
            editor.set_text_raw(&text);
        }
    }
}

#[derive(Clone)]
pub struct RequestModel {
    /// The currently active editor
    pub editor: TextEditor,

    /// The metadata
    pub metadata: String,

    /// The window size in percentage.
    pub window_size: u16,

    /// Hit-test area of the request editor
    pub content_area: Option<Rect>,

    /// Hit-test area of the sparkle that fills the request with AI
    pub ai_button: Option<Rect>,
}

impl RequestModel {
    /// Returns a request model.
    pub fn new() -> Self {
        Self {
            editor: TextEditor::new(),
            metadata: String::new(),
            window_size: 50,
            content_area: None,
            ai_button: None,
        }
    }

    /// Loads a new request message template into the editor.
    pub fn load_template(&mut self, method: &MethodDescriptor) {
        let json = describe::example(&method.input())
            .to_json()
            .map_or("{}".to_string(), |json| try_pretty_format_json(&json));
        self.editor.set_text_raw(&json);
    }

    pub fn set_text(&mut self, text: &str) {
        self.editor.set_text_raw(text);
    }

    pub fn set_error(&mut self, error: ErrorKind) {
        self.editor.set_error(Some(error));
    }

    pub fn increase_window_size(&mut self) {
        self.window_size = (self.window_size + 10).min(90);
    }

    pub fn decrease_window_size(&mut self) {
        self.window_size = self.window_size.saturating_sub(10).max(10);
    }
}

#[derive(Clone)]
pub struct ResponseModel {
    // The response text field
    pub editor: TextEditor,

    /// The response headers and trailers as JSON
    pub metadata: TextEditor,

    /// Whether the metadata is shown instead of the messages
    pub show_metadata: bool,

    headers: Metadata,

    trailers: Metadata,

    /// Hit-test area of the response editor
    pub content_area: Option<Rect>,
}

impl ResponseModel {
    /// Returns a response model.
    pub fn new() -> Self {
        Self {
            editor: TextEditor::new(),
            metadata: TextEditor::new(),
            show_metadata: false,
            headers: Metadata::new(),
            trailers: Metadata::new(),
            content_area: None,
        }
    }

    /// Returns the editor that is shown, the messages or the metadata.
    pub fn visible_editor(&mut self) -> &mut TextEditor {
        if self.show_metadata {
            &mut self.metadata
        } else {
            &mut self.editor
        }
    }

    pub fn set_headers(&mut self, headers: Metadata) {
        self.headers = headers;
        self.update_metadata();
    }

    pub fn set_trailers(&mut self, trailers: Metadata) {
        self.trailers = trailers;
        self.update_metadata();
    }

    pub fn clear_metadata(&mut self) {
        self.headers = Metadata::new();
        self.trailers = Metadata::new();
        self.update_metadata();
    }

    fn update_metadata(&mut self) {
        let json = serde_json::json!({ "headers": self.headers, "trailers": self.trailers });
        let text = serde_json::to_string_pretty(&json).unwrap_or_default();
        self.metadata.set_text_raw(&text);
    }

    /// Clears the response
    pub fn clear(&mut self) {
        self.editor = TextEditor::new();
    }

    pub fn set_text(&mut self, text: &str) {
        self.editor.set_text_raw(text);
    }

    pub fn set_error(&mut self, error: ErrorKind) {
        self.editor.set_error(Some(error));
    }
}

/// Convenienve method to retty format a json string and just return
/// the input if formatting fails.
fn try_pretty_format_json(input: &str) -> String {
    pretty_format_json(input).unwrap_or_else(|_| input.to_string())
}

fn unmarshal_message(message: &Message) -> RequestResult {
    if let Ok(json) = message.to_json() {
        let formatted_json = try_pretty_format_json(&json);
        RequestResult::data(formatted_json)
    } else {
        let err = ErrorKind::format_error("failed to parse json".to_string());
        RequestResult::error(err)
    }
}
