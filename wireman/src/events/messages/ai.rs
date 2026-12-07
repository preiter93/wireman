use crate::context::AppContext;
use crate::widgets::editor::TextEditor;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::backend::Backend;
use ratatui::Terminal;

pub fn handle_dialog_key_event<B: Backend>(
    ctx: &mut AppContext,
    event: KeyEvent,
    terminal: &mut Terminal<B>,
) {
    let ai = &mut ctx.messages.borrow_mut().ai;
    let can_close = ai
        .dialog
        .as_ref()
        .is_some_and(TextEditor::accepts_shortcuts);

    match event.code {
        KeyCode::Enter => ai.submit(),
        KeyCode::Esc if can_close => ai.dialog = None,
        _ => {
            if let Some(dialog) = &mut ai.dialog {
                dialog.on_key(event, terminal);
            }
        }
    }
}
