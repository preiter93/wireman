use std::sync::OnceLock;
use wireman_config::config::Keymap;
use wireman_event_handler::{KeyCode, KeyEvent, KeyModifiers};

static KEYMAP: OnceLock<Keymap> = OnceLock::new();

/// Sets the keymap of the editors. Changing it needs a restart.
pub fn init(keymap: Keymap) {
    let _ = KEYMAP.set(keymap);
}

/// Returns the keymap of the editors.
pub fn get() -> Keymap {
    KEYMAP.get().copied().unwrap_or_default()
}

/// Returns the shortcuts of a page. In emacs mode the editor is always typing,
/// so shortcuts move to keys that don't type and don't clash with emacs.
pub fn shortcuts<E>(map: Vec<(KeyEvent, E)>) -> Vec<(KeyEvent, E)> {
    if get() == Keymap::Vim {
        return map;
    }

    map.into_iter()
        .filter_map(|(key, event)| Some((emacs_key(key)?, event)))
        .collect()
}

/// Returns the emacs key of a vim shortcut, or `None` for a letter that only types.
fn emacs_key(key: KeyEvent) -> Option<KeyEvent> {
    let KeyCode::Char(character) = key.code else {
        return Some(key);
    };

    if key.modifiers == KeyModifiers::ctrl() {
        let emacs_key = match character {
            'f' => KeyEvent::alt(KeyCode::Char('q')),
            's' => KeyEvent::ctrl(KeyCode::Char('x')),
            'y' => KeyEvent::alt(KeyCode::Char('c')),
            'a' => KeyEvent::alt(KeyCode::Char('a')),
            'd' => KeyEvent::alt(KeyCode::Char('x')),
            _ => key,
        };
        return Some(emacs_key);
    }

    if key.modifiers == KeyModifiers::shift() {
        let emacs_key = match character {
            'Y' => KeyEvent::alt(KeyCode::Char('w')),
            _ => KeyEvent::alt(KeyCode::Char(character.to_ascii_lowercase())),
        };
        return Some(emacs_key);
    }

    if key.modifiers == KeyModifiers::new() {
        return match character {
            '1'..='5' | '-' => Some(KeyEvent::alt(KeyCode::Char(character))),
            '+' => Some(KeyEvent::alt(KeyCode::Char('='))),
            _ => None,
        };
    }

    Some(key)
}
