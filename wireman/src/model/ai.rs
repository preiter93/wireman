use crate::events::InternalStreamData;
use crate::features::ai;
use crate::widgets::editor::TextEditor;
use edtui::EditorMode;
use std::time::Instant;
use tokio::sync::mpsc::Sender;
use tokio::task::JoinHandle;
use wireman_config::config::AiConfig;

#[derive(Default)]
pub struct AiModel {
    pub dialog: Option<TextEditor>,
    /// The prompt that is sent on the next frame.
    pub dispatch: Option<String>,
    pub running_since: Option<Instant>,
    handler: Option<JoinHandle<()>>,
}

impl AiModel {
    pub fn open_dialog(&mut self) {
        let mut editor = TextEditor::single();
        editor.state.mode = EditorMode::Insert;
        self.dialog = Some(editor);
    }

    pub fn submit(&mut self) {
        if let Some(dialog) = self.dialog.take() {
            self.dispatch = Some(dialog.get_text_raw());
        }
    }

    pub fn start(&mut self, config: &AiConfig, prompt: String, sender: Sender<InternalStreamData>) {
        self.running_since = Some(Instant::now());
        let command = config.command.clone();
        self.handler = Some(tokio::spawn(ai::ask(
            command,
            config.timeout(),
            prompt,
            sender,
        )));
    }

    pub fn stop(&mut self) {
        if let Some(handler) = self.handler.take() {
            handler.abort();
        }
        self.running_since = None;
    }

    pub fn is_running(&self) -> bool {
        self.running_since.is_some()
    }
}
