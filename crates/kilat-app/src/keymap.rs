//! Pasang keybinding dari `keymap.toml` ke aksi GPUI.

use std::rc::Rc;

use gpui_kit::component::input::{Redo, Undo};
use gpui_kit::*;
use kilat_config::Keymap;

use crate::{
    CloseTab, DuplicateLine, Find, FindInProject, FindReplace, GoToLine, MoveLineDown, MoveLineUp,
    NewFile, NextTab, OpenFolder, OpenSettings, PreviousTab, QuickOpenFile, Quit, ReopenClosedTab,
    Save, SaveAll, SelectNextOccurrence, ToggleLineComment, ToggleSidebar, ToggleSoftWrap, ZoomIn,
    ZoomOut, ZoomReset,
};

/// Aksi GPUI untuk nama aksi di keymap. `None` untuk aksi yang belum
/// diimplementasi (tombolnya dibiarkan tidak terikat).
pub fn action_for(name: &str) -> Option<Box<dyn Action>> {
    let action: Box<dyn Action> = match name {
        "quit" => Box::new(Quit),
        "toggle_sidebar" => Box::new(ToggleSidebar),
        "close_tab" => Box::new(CloseTab),
        "reopen_closed_tab" => Box::new(ReopenClosedTab),
        "next_tab" => Box::new(NextTab),
        "previous_tab" => Box::new(PreviousTab),
        "new_file" => Box::new(NewFile),
        "quick_open" => Box::new(QuickOpenFile),
        "find" => Box::new(Find),
        "replace" => Box::new(FindReplace),
        "find_in_project" => Box::new(FindInProject),
        "select_next_occurrence" => Box::new(SelectNextOccurrence),
        "toggle_line_comment" => Box::new(ToggleLineComment),
        "duplicate_line" => Box::new(DuplicateLine),
        "move_line_up" => Box::new(MoveLineUp),
        "move_line_down" => Box::new(MoveLineDown),
        "toggle_soft_wrap" => Box::new(ToggleSoftWrap),
        "open_folder" => Box::new(OpenFolder),
        "go_to_line" => Box::new(GoToLine),
        "zoom_in" => Box::new(ZoomIn),
        "zoom_out" => Box::new(ZoomOut),
        "zoom_reset" => Box::new(ZoomReset),
        "open_settings" => Box::new(OpenSettings),
        "save" => Box::new(Save),
        "save_all" => Box::new(SaveAll),
        "undo" => Box::new(Undo),
        "redo" => Box::new(Redo),
        _ => return None,
    };
    Some(action)
}

/// Aksi yang tombol default-nya juga dipakai gpui-component di konteks
/// `Input` (Cmd+F = Search, Cmd+Shift+F = Replace bawaan). Binding Kilat
/// didaftarkan ulang di konteks itu supaya menang (binding yang didaftarkan
/// belakangan menang pada kedalaman konteks yang sama).
const INPUT_OVERRIDES: &[&str] = &["find", "replace", "find_in_project"];

/// Aksi edit yang hanya berlaku saat editor kode fokus (bukan saat mengetik
/// di find bar atau quick open).
const EDITOR_ACTIONS: &[&str] = &[
    "select_next_occurrence",
    "toggle_line_comment",
    "duplicate_line",
    "move_line_up",
    "move_line_down",
    "toggle_soft_wrap",
];
const EDITOR_CONTEXT: &str = "Input && mode == editor";

/// Daftarkan semua binding aktif. Keystroke yang tidak valid dilaporkan ke
/// log dan dilewati.
pub fn bind(keymap: &Keymap, cx: &mut App) {
    let mut bindings = Vec::new();
    for binding in keymap.bindings() {
        let Some(keystroke) = binding.keystroke.as_deref() else {
            continue;
        };
        let Some(action) = action_for(&binding.action) else {
            continue;
        };
        let action_name = binding.action.as_str();
        let contexts: &[Option<&str>] = if INPUT_OVERRIDES.contains(&action_name) {
            &[None, Some("Input")]
        } else if EDITOR_ACTIONS.contains(&action_name) {
            &[Some(EDITOR_CONTEXT)]
        } else {
            &[None]
        };
        for context in contexts {
            let predicate =
                context.and_then(|context| KeyBindingContextPredicate::parse(context).ok());
            match KeyBinding::load(
                keystroke,
                action.boxed_clone(),
                predicate.map(Rc::new),
                false,
                None,
                cx,
            ) {
                Ok(key_binding) => bindings.push(key_binding),
                Err(err) => tracing::warn!(
                    action = binding.action,
                    "keystroke `{keystroke}` tidak valid: {err}"
                ),
            }
        }
    }
    tracing::debug!(count = bindings.len(), "keybinding dipasang");
    cx.bind_keys(bindings);
}

#[cfg(test)]
mod tests {
    use gpui_kit::Keystroke;
    use kilat_config::keymap::DEFAULT_BINDINGS;

    use super::action_for;

    #[test]
    fn default_keystrokes_parse() {
        for (action, keys) in DEFAULT_BINDINGS {
            for key in keys.split_whitespace() {
                assert!(
                    Keystroke::parse(key).is_ok(),
                    "keystroke default `{key}` untuk {action} tidak valid"
                );
            }
        }
    }

    #[test]
    fn every_default_action_is_implemented() {
        for (action, _) in DEFAULT_BINDINGS {
            assert!(
                action_for(action).is_some(),
                "aksi `{action}` belum dipetakan"
            );
        }
    }

    #[test]
    fn implemented_actions_resolve() {
        assert!(action_for("quit").is_some());
        for name in [
            "toggle_sidebar",
            "close_tab",
            "reopen_closed_tab",
            "next_tab",
            "previous_tab",
            "new_file",
            "quick_open",
            "find",
            "replace",
            "find_in_project",
            "select_next_occurrence",
            "toggle_line_comment",
            "duplicate_line",
            "move_line_up",
            "move_line_down",
            "toggle_soft_wrap",
            "save",
            "save_all",
            "undo",
            "redo",
        ] {
            assert!(action_for(name).is_some(), "{name}");
        }
        assert!(action_for("terbang").is_none());
    }
}
