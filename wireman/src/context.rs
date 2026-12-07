use std::{
    cell::RefCell,
    error::Error,
    rc::Rc,
    time::{Duration, Instant},
};

use luna_grpc::Schema;
use ratatui::{layout::Direction, prelude::Rect};
use wireman_config::Config;

use crate::model::{
    configuration::ConfigurationModel, headers::HeadersModel, history::HistoryModel,
    reflection::ReflectionModel, MessagesModel, SelectionModel,
};
use crate::view::splash::SPLASH_DURATION;
use crate::widgets::info::Info;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Default)]
pub struct UiState {
    pub navbar_tabs: Option<[Rect; 3]>,
    pub history_tabs: Option<[Rect; 5]>,
    pub main_split: Direction,
}

pub struct AppContext {
    /// The main tab.
    pub tab: Tab,

    /// The index of the selection sub window.
    pub selection_tab: SelectionTab,

    /// The index of the messages sub window.
    pub messages_tab: MessagesTab,

    /// Holds the data for the help modal dialog. Only non-None
    /// if the help modal dialog is open.
    pub help: Option<HelpContext>,

    /// The info dialog of the highlighted service and method, if open.
    pub info: Option<Info>,

    /// Disable root key events. Disables keys such as
    /// quit when an editor is in insert mode.
    pub disable_root_events: bool,

    pub notice: Option<(&'static str, Instant)>,

    /// When the start screen was shown, until it ends or a key skips it.
    pub splash_since: Option<Instant>,

    /// The model for the services and methods list
    pub selection: Rc<RefCell<SelectionModel>>,

    /// The model for server reflection
    pub reflection: Rc<RefCell<ReflectionModel>>,

    /// The model for the request and response messages
    pub messages: Rc<RefCell<MessagesModel>>,

    /// The model for the headers
    pub headers: Rc<RefCell<HeadersModel>>,

    /// The model for the history
    pub history: Rc<RefCell<HistoryModel>>,

    /// Common UI state (e.g., navbar tabs hit-test areas)
    pub ui: Rc<RefCell<UiState>>,

    /// The model for the configuration dialog
    pub configuration: Rc<RefCell<ConfigurationModel>>,
}

pub struct HelpContext {
    pub(crate) groups: Vec<(&'static str, Vec<(String, String)>)>,
    pub(crate) scroll: usize,
}

impl HelpContext {
    pub fn new(groups: Vec<(&'static str, Vec<(String, String)>)>) -> Self {
        Self { groups, scroll: 0 }
    }
}

const NOTICE_DURATION: Duration = Duration::from_secs(2);

impl AppContext {
    pub fn notify(&mut self, text: &'static str) {
        self.notice = Some((text, Instant::now()));
    }

    pub fn notice(&self) -> Option<&'static str> {
        let (text, since) = self.notice?;
        (since.elapsed() < NOTICE_DURATION).then_some(text)
    }

    pub fn splash(&self) -> Option<Instant> {
        self.splash_since
            .filter(|since| since.elapsed() < SPLASH_DURATION)
    }

    pub fn new(env: &Config, config_file: Option<String>) -> Result<Self> {
        // The proto descriptor
        let descriptor = Schema::from_files(env.includes(), env.files())?;

        // The history model
        let history = Rc::new(RefCell::new(HistoryModel::new(env)));

        // The metadata model
        let server_address = env.server.default_address.clone().unwrap_or_default();
        let server_auth_header = env.server.default_auth_header.clone().unwrap_or_default();
        let headers = Rc::new(RefCell::new(HeadersModel::new(
            &server_address,
            &server_auth_header,
            Rc::clone(&history),
        )));

        // The selection model
        let selection = Rc::new(RefCell::new(SelectionModel::new(descriptor, env)));

        // The configuration model.
        let configuration = Rc::new(RefCell::new(ConfigurationModel::new(config_file)));

        // The reflection model
        let reflection = Rc::new(RefCell::new(ReflectionModel::new(
            Rc::clone(&headers),
            Rc::clone(&selection),
        )));

        // The messages model
        let messages = Rc::new(RefCell::new(MessagesModel::new(
            env,
            Rc::clone(&headers),
            Rc::clone(&history),
        )));

        // The ui model
        let mut ui = UiState::default();
        let theme = wireman_theme::Theme::global();
        ui.main_split = theme.layout.main_split;

        Ok(Self {
            tab: Tab::default(),
            selection_tab: SelectionTab::default(),
            messages_tab: MessagesTab::default(),
            disable_root_events: false,
            notice: None,
            splash_since: Some(Instant::now()),
            help: None,
            info: None,
            selection,
            messages,
            headers,
            history,
            reflection,
            ui: Rc::new(RefCell::new(ui)),
            configuration,
        })
    }

    pub fn reload(&mut self, env: &Config) {
        let Ok(descriptor) = Schema::from_files(env.includes(), env.files()) else {
            return;
        };

        self.selection.borrow_mut().reload(descriptor, env);
        self.messages.borrow_mut().config = env.clone();
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum Tab {
    #[default]
    Selection,
    Messages,
    Headers,
}
impl Tab {
    pub fn next(self) -> Self {
        match &self {
            Self::Selection => Self::Headers,
            Self::Headers => Self::Messages,
            Self::Messages => Self::Selection,
        }
    }
    pub fn prev(self) -> Self {
        match &self {
            Self::Selection => Self::Messages,
            Self::Headers => Self::Selection,
            Self::Messages => Self::Headers,
        }
    }
    pub fn index(self) -> usize {
        match &self {
            Self::Selection => 0,
            Self::Messages => 2,
            Self::Headers => 1,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum SelectionTab {
    #[default]
    Services,
    Methods,
    SearchServices,
    SearchMethods,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum MessagesTab {
    #[default]
    Request,
    Response,
}
