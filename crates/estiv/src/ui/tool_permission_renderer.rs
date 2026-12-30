//! Live-gerenderter Permission-Dialog für Tool-Aufrufe.
//!
//! Ablauf: `main.rs` macht die persistenten Prints (z. B. die Ankündigung
//! des Tool-Calls), danach zeigt [`ask_permission`] den Dialog als
//! Live-Region unter der aktuellen Cursorposition. Bei der Entscheidung
//! kollabiert der Dialog zu genau einer committed Zeile – der Dialog
//! selbst bleibt nicht im Scrollback stehen.
//!
//! Zweistufiges Permission-Modell:
//! - `ToolPermission` (Never/Ask/Always) ist das *Konfigurations*-Konzept
//!   aus der tools.toml und steuert, OB überhaupt gefragt wird
//!   (Never/Always = nie fragen, Ask = Dialog zeigen).
//! - [`PermissionDecision`] ist das *Ergebnis* des Dialogs, also das,
//!   was der User tatsächlich angeklickt hat.

use std::io::{self, Write};

use crossterm::{
    cursor::{RestorePosition, SavePosition},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    style::Stylize,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

use super::input::AMBER;

/// Entscheidung des Users im Permission-Dialog.
///
/// Bewusst getrennt von `ToolPermission` aus der Library: Jenes ist ein
/// Konfigurations-Konzept (steuert, ob überhaupt gefragt wird), dieses
/// hier ist das Ergebnis der Nutzerinteraktion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionDecision {
    /// Einmalig ausführen, nichts merken – nächstes Mal wieder fragen.
    AllowOnce,
    /// Ausführen und die Entscheidung merken (Session-Allowlist, ggf. Config).
    AllowAlways,
    /// Nicht ausführen.
    Deny,
}

const OPTION_LABELS: [&str; 3] = [
    "Einmalig erlauben",
    "Immer erlauben",
    "Ablehnen",
];

const MAX_ARGS_CHARS: usize = 200;

/// Zeigt den Permission-Dialog als Live-Region an und blockiert, bis der
/// User entschieden hat. Gibt die Entscheidung als [`PermissionDecision`]
/// zurück.
///
/// `arguments` ist der rohe JSON-String aus dem Tool-Call
/// (`arguments.as_deref()` auf dem `Option<String>` aus `ModelOutput::ToolCall`).
pub fn ask_permission(tool_name: &str, arguments: Option<&str>) -> PermissionDecision {
    let mut dialog = PermissionDialog::new(tool_name, arguments);

    enable_raw_mode().expect("raw mode on");
    execute!(io::stdout(), SavePosition).expect("save cursor");

    dialog.render();
    let decision = dialog.key_loop();
    dialog.collapse(&decision);

    disable_raw_mode().expect("raw mode off");
    decision
}

fn decision_for_choice(index: usize) -> PermissionDecision {
    match index {
        0 => PermissionDecision::AllowOnce,
        1 => PermissionDecision::AllowAlways,
        _ => PermissionDecision::Deny,
    }
}

/// Bereitet die Argument-Anzeige auf: JSON hübsch eingerückt wenn möglich,
/// sonst Rohtext, auf MAX_ARGS_CHARS gekürzt.
fn format_args(arguments: Option<&str>) -> String {
    let Some(raw) = arguments else {
        return String::new();
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let pretty = serde_json::from_str::<serde_json::Value>(trimmed)
        .ok()
        .and_then(|v| serde_json::to_string_pretty(&v).ok())
        .unwrap_or_else(|| trimmed.to_string());
    let mut chars = pretty.chars();
    let truncated: String = chars.by_ref().take(MAX_ARGS_CHARS).collect();
    if chars.next().is_some() {
        format!("{} …", truncated)
    } else {
        truncated
    }
}

struct PermissionDialog {
    tool_name: String,
    args_display: String,
    selected: usize,
}

impl PermissionDialog {
    fn new(tool_name: &str, arguments: Option<&str>) -> Self {
        Self {
            tool_name: tool_name.to_string(),
            args_display: format_args(arguments),
            selected: 0,
        }
    }

    /// Zeichnet die komplette Live-Region neu. Durch `RestorePosition`
    /// steht der Cursor dabei immer am Anker – egal wo er zuletzt war.
    /// `Clear(FromCursorDown)` wischt dadurch immer die ganze Region.
    fn render(&self) {
        let mut out = io::stdout();
        execute!(out, RestorePosition, Clear(ClearType::FromCursorDown)).unwrap();

        print!("\r\n");
        print!(
            "{} möchte ausgeführt werden\r\n",
            self.tool_name.as_str().bold().with(AMBER)
        );
        if !self.args_display.is_empty() {
            for line in self.args_display.lines() {
                print!("  {}\r\n", line.dim());
            }
        }
        print!("\r\n");
        for (i, label) in OPTION_LABELS.iter().enumerate() {
            if i == self.selected {
                print!("{} [{}] {}\r\n", "❯".with(AMBER), i + 1, label);
            } else {
                print!("  [{}] {}\r\n", i + 1, label);
            }
        }
        print!("\r\n");
        print!(
            "{}\r\n",
            "↑/↓ auswählen · 1-3 Direktwahl · Enter bestätigen · Esc abbrechen".dim()
        );
        out.flush().unwrap();
    }

    fn key_loop(&mut self) -> PermissionDecision {
        loop {
            let ev = event::read().expect("key event");
            let Event::Key(KeyEvent {
                code,
                modifiers,
                kind: KeyEventKind::Press,
                ..
            }) = ev
            else {
                continue;
            };
            match (code, modifiers) {
                (KeyCode::Up, _) => {
                    self.selected = self.selected.saturating_sub(1);
                    self.render();
                }
                (KeyCode::Down, _) => {
                    self.selected = (self.selected + 1) % OPTION_LABELS.len();
                    self.render();
                }
                (KeyCode::Char(c), m) if m.is_empty() && ('1'..='3').contains(&c) => {
                    return decision_for_choice(c as usize - '1' as usize);
                }
                (KeyCode::Enter, _) => return decision_for_choice(self.selected),
                (KeyCode::Esc, _) => return PermissionDecision::Deny,
                (KeyCode::Char('c'), m) if m.contains(KeyModifiers::CONTROL) => {
                    return PermissionDecision::Deny;
                }
                _ => {}
            }
        }
    }

    /// Ersetzt die Live-Region durch genau eine committed Zeile – der
    /// Dialog selbst verschwindet, nur die Entscheidung bleibt stehen.
    fn collapse(&self, decision: &PermissionDecision) {
        let mut out = io::stdout();
        execute!(out, RestorePosition, Clear(ClearType::FromCursorDown)).unwrap();
        let text = match decision {
            PermissionDecision::AllowOnce => format!("{} → einmalig erlaubt", self.tool_name),
            PermissionDecision::AllowAlways => format!("{} → immer erlaubt", self.tool_name),
            PermissionDecision::Deny => format!("{} → abgelehnt", self.tool_name),
        };
        print!("{}\r\n", text.dim());
        out.flush().unwrap();
    }
}
