use serde::{Deserialize, Serialize};

use crate::constants;
use crate::i18n::format_text;
use crate::keys::{self, KeyboardLayout};
use crate::texts;
use flexpad_shared::protocol::MAX_DELAY_MS;

// Constants

const CHORD_DELAY_MS: u32 = 50;

// Types

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MacroAction {
    Press(String),
    Release(String),
    Delay(u32),
    Media(String),
    Text(String),
}

impl std::fmt::Display for MacroAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            MacroAction::Press(key) => format_text(texts::ACTION_PRESS, &[("key", key)]),
            MacroAction::Release(key) => format_text(texts::ACTION_RELEASE, &[("key", key)]),
            MacroAction::Delay(ms) => format_text(texts::ACTION_DELAY, &[("ms", &ms.to_string())]),
            MacroAction::Media(name) => format_text(
                texts::ACTION_MEDIA,
                &[("name", &constants::media_label(name))],
            ),
            MacroAction::Text(text) => {
                format_text(texts::ACTION_TEXT, &[("text", &text.replace('\n', "\\n"))])
            }
        };
        f.write_str(&label)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Macro {
    #[serde(default)]
    pub actions: Vec<MacroAction>,
}

impl Macro {
    pub fn migrate_keys(&mut self) {
        for action in &mut self.actions {
            if let MacroAction::Press(key) | MacroAction::Release(key) = action
                && let Some(code) = keys::code_for(key)
            {
                *key = code.to_string();
            }
        }
    }
}

// Presets

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Chord(&'static [&'static str]),
}

impl Preset {
    pub fn to_macro(self, layout: KeyboardLayout) -> Macro {
        match self {
            Preset::Chord(names) => shortcut(names, layout),
        }
    }
}

pub fn shortcut<K: AsRef<str>>(names: &[K], layout: KeyboardLayout) -> Macro {
    let codes: Vec<&str> = names
        .iter()
        .map(|name| keys::shortcut_key(name.as_ref(), layout))
        .collect();
    chord(&codes)
}

pub fn chord<K: AsRef<str>>(keys: &[K]) -> Macro {
    let actions = keys
        .iter()
        .map(|key| MacroAction::Press(key.as_ref().to_string()))
        .chain([MacroAction::Delay(CHORD_DELAY_MS)])
        .chain(
            keys.iter()
                .rev()
                .map(|key| MacroAction::Release(key.as_ref().to_string())),
        )
        .collect();
    Macro { actions }
}

pub fn media(name: &str) -> Macro {
    Macro {
        actions: vec![MacroAction::Media(name.to_string())],
    }
}

// Delays

pub fn parse_delay(input: &str) -> Option<u32> {
    input.trim().parse().ok().filter(|&ms| ms <= MAX_DELAY_MS)
}

// Legacy strings

pub fn parse_legacy(macro_str: &str) -> Macro {
    let mut actions = Vec::new();
    for token in macro_str.split(',') {
        let trimmed = token.trim();
        let action = if let Some(key) = trimmed.strip_prefix("P:") {
            Some(MacroAction::Press(key.to_string()))
        } else if let Some(key) = trimmed.strip_prefix("R:") {
            Some(MacroAction::Release(key.to_string()))
        } else if let Some(ms) = trimmed.strip_prefix("D:") {
            ms.parse().ok().map(MacroAction::Delay)
        } else if let Some(name) = trimmed.strip_prefix("MEDIA:") {
            Some(MacroAction::Media(name.to_string()))
        } else if let Some(text) = trimmed.strip_prefix("TEXT:") {
            Some(MacroAction::Text(text.replace("\\n", "\n")))
        } else if let Some(MacroAction::Text(text)) = actions.last_mut() {
            text.push(',');
            text.push_str(&token.replace("\\n", "\n"));
            None
        } else {
            None
        };
        actions.extend(action);
    }
    let mut parsed = Macro { actions };
    parsed.migrate_keys();
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actions(json: &str) -> Vec<MacroAction> {
        serde_json::from_str::<Macro>(json).unwrap().actions
    }

    // Format

    #[test]
    fn serializes_actions_as_single_member_objects() {
        let value = Macro {
            actions: vec![
                MacroAction::Press("ControlLeft".to_string()),
                MacroAction::Delay(50),
                MacroAction::Release("ControlLeft".to_string()),
                MacroAction::Media("mute".to_string()),
                MacroAction::Text("Hello".to_string()),
            ],
        };

        assert_eq!(
            serde_json::to_string(&value).unwrap(),
            r#"{"actions":[{"press":"ControlLeft"},{"delay":50},{"release":"ControlLeft"},{"media":"mute"},{"text":"Hello"}]}"#
        );
    }

    #[test]
    fn reads_the_firmware_example() {
        assert_eq!(
            actions(
                r#"{"actions":[{"press":"ControlLeft"},{"press":"KeyC"},{"delay":50},{"release":"KeyC"},{"release":"ControlLeft"}]}"#
            ),
            Preset::Chord(&["ControlLeft", "KeyC"])
                .to_macro(KeyboardLayout::default())
                .actions
        );
        assert!(actions("{}").is_empty());
    }

    #[test]
    fn rejects_unknown_actions() {
        assert!(serde_json::from_str::<Macro>(r#"{"actions":[{"jump":1}]}"#).is_err());
        assert!(serde_json::from_str::<Macro>(r#"{"actions":["P:a"]}"#).is_err());
    }

    fn assert_roundtrip(text: &str) {
        let value = Macro {
            actions: vec![MacroAction::Text(text.to_string()), MacroAction::Delay(10)],
        };

        let json = serde_json::to_string(&value).unwrap();

        assert_eq!(
            serde_json::from_str::<Macro>(&json).unwrap(),
            value,
            "{json}"
        );
    }

    #[test]
    fn roundtrip_keeps_text_unchanged() {
        assert_roundtrip("xyz XYZ");
        assert_roundtrip("Größe ändern");
        assert_roundtrip("Hello, world");
        assert_roundtrip(r#" C:\new\folder "quoted" "#);
        assert_roundtrip("first\nsecond");
    }

    // Presets

    #[test]
    fn chords_press_in_order_and_release_in_reverse() {
        assert_eq!(
            Preset::Chord(&["ControlLeft", "ShiftLeft", "Escape"])
                .to_macro(KeyboardLayout::default())
                .actions,
            vec![
                MacroAction::Press("ControlLeft".to_string()),
                MacroAction::Press("ShiftLeft".to_string()),
                MacroAction::Press("Escape".to_string()),
                MacroAction::Delay(50),
                MacroAction::Release("Escape".to_string()),
                MacroAction::Release("ShiftLeft".to_string()),
                MacroAction::Release("ControlLeft".to_string()),
            ]
        );
        assert_eq!(
            media("mute").actions,
            vec![MacroAction::Media("mute".to_string())]
        );
    }

    // Legacy strings

    #[test]
    fn parse_legacy_reads_all_action_types_and_migrates_keys() {
        assert_eq!(
            parse_legacy(" P:lctrl , P:c,D:50,R:c,R:lctrl,MEDIA:vol_up,TEXT:Hello").actions,
            vec![
                MacroAction::Press("ControlLeft".to_string()),
                MacroAction::Press("KeyC".to_string()),
                MacroAction::Delay(50),
                MacroAction::Release("KeyC".to_string()),
                MacroAction::Release("ControlLeft".to_string()),
                MacroAction::Media("vol_up".to_string()),
                MacroAction::Text("Hello".to_string()),
            ]
        );
    }

    #[test]
    fn parse_legacy_returns_nothing_for_empty_input() {
        assert!(parse_legacy("").actions.is_empty());
        assert!(parse_legacy("   ").actions.is_empty());
    }

    #[test]
    fn parse_legacy_skips_unknown_and_invalid_tokens() {
        assert_eq!(
            parse_legacy("X:foo,D:abc,D:-5,P:hyper,garbage").actions,
            vec![MacroAction::Press("hyper".to_string())]
        );
    }

    #[test]
    fn parse_legacy_keeps_commas_and_line_breaks_in_text() {
        assert_eq!(
            parse_legacy(r"TEXT:Hello, world\nbye,D:10").actions,
            vec![
                MacroAction::Text("Hello, world\nbye".to_string()),
                MacroAction::Delay(10),
            ]
        );
    }

    // Delays

    #[test]
    fn delays_must_be_numbers_up_to_the_firmware_limit() {
        assert_eq!(parse_delay("50"), Some(50));
        assert_eq!(parse_delay(" 0 "), Some(0));
        assert_eq!(parse_delay("60000"), Some(MAX_DELAY_MS));
        assert_eq!(parse_delay("60001"), None);
        assert_eq!(parse_delay("5O"), None);
        assert_eq!(parse_delay(""), None);
        assert_eq!(parse_delay("-1"), None);
    }
}
