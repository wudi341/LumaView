use gpui::Keystroke;
use lumaview::command::{Command, Overrides};

/// 'mod' denotes Command on macOS and Control on other platforms. Ignore
/// Fn because some keyboards send it automatically with arrows and F keys.
pub fn key(stroke: &Keystroke) -> String {
    let mods = stroke.modifiers;
    let mac = cfg!(target_os = "macos");
    let mut chord = String::new();
    if mac && mods.control {
        chord.push_str("ctrl-");
    }
    if if mac { mods.platform } else { mods.control } {
        chord.push_str("mod-");
    }
    if !mac && mods.platform {
        chord.push_str("super-");
    }
    if mods.alt {
        chord.push_str("alt-");
    }
    if mods.shift {
        chord.push_str("shift-");
    }
    chord.push_str(&stroke.key.to_ascii_lowercase());
    chord
}

pub fn display(cmd: Command, overrides: &Overrides) -> String {
    let mac = cfg!(target_os = "macos");
    let mut rest = cmd.shortcut(overrides);
    let mut value = String::new();
    for (part, win, apple) in [
        ("ctrl-", "Ctrl+", "⌃"),
        ("mod-", "Ctrl+", "⌘"),
        ("super-", "Super+", "⌘"),
        ("alt-", "Alt+", "⌥"),
        ("shift-", "Shift+", "⇧"),
    ] {
        if let Some(suffix) = rest.strip_prefix(part) {
            value.push_str(if mac { apple } else { win });
            rest = suffix;
        }
    }
    value.push_str(&match rest {
        "left" => "←".into(),
        "right" => "→".into(),
        "up" => "↑".into(),
        "down" => "↓".into(),
        "escape" => "Esc".into(),
        "enter" => "Enter".into(),
        "space" => "Space".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "pageup" => "PgUp".into(),
        "pagedown" => "PgDn".into(),
        other => other.to_uppercase(),
    });
    value
}
