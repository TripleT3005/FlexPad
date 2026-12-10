use crate::i18n;
use crate::macros::Preset;
use crate::texts;

// Pins

pub const FIRMWARE_PINS: &[u8] = &flexpad_shared::components::INPUT_PINS;

// Media keys

pub const MEDIA_ACTIONS: &[(&str, &str)] = &[
    (texts::MEDIA_VOL_UP, "vol_up"),
    (texts::MEDIA_VOL_DOWN, "vol_down"),
    (texts::MEDIA_MUTE, "mute"),
    (texts::MEDIA_NEXT, "next"),
    (texts::MEDIA_PREV, "prev"),
    (texts::MEDIA_PLAY, "play"),
];

pub fn media_label(action: &str) -> String {
    MEDIA_ACTIONS
        .iter()
        .find(|&&(_, known)| known == action)
        .map_or_else(|| action.to_string(), |&(label, _)| i18n::text(label))
}

// Presets

pub const PRESETS: &[(&str, Preset)] = &[
    (texts::PRESET_COPY, Preset::Chord(&["ControlLeft", "KeyC"])),
    (texts::PRESET_PASTE, Preset::Chord(&["ControlLeft", "KeyV"])),
    (texts::PRESET_CUT, Preset::Chord(&["ControlLeft", "KeyX"])),
    (texts::PRESET_FIND, Preset::Chord(&["ControlLeft", "KeyF"])),
    (
        texts::PRESET_NEW_TAB,
        Preset::Chord(&["ControlLeft", "KeyT"]),
    ),
    (
        texts::PRESET_CLOSE_TAB,
        Preset::Chord(&["ControlLeft", "KeyW"]),
    ),
    (
        texts::PRESET_SELECT_ALL,
        Preset::Chord(&["ControlLeft", "KeyA"]),
    ),
    (
        texts::PRESET_TASK_MANAGER,
        Preset::Chord(&["ControlLeft", "ShiftLeft", "Escape"]),
    ),
    (
        texts::PRESET_LOCK_WINDOWS,
        Preset::Chord(&["MetaLeft", "KeyL"]),
    ),
    (
        texts::PRESET_LOCK_GNOME,
        Preset::Chord(&["ControlLeft", "AltLeft", "KeyL"]),
    ),
    (
        texts::PRESET_FILE_EXPLORER,
        Preset::Chord(&["MetaLeft", "KeyE"]),
    ),
    (
        texts::PRESET_EMOJI_PICKER,
        Preset::Chord(&["MetaLeft", "Period"]),
    ),
    (
        texts::PRESET_CLOSE_WINDOW,
        Preset::Chord(&["AltLeft", "F4"]),
    ),
    (
        texts::PRESET_TERMINAL,
        Preset::Chord(&["ControlLeft", "AltLeft", "KeyT"]),
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::KeyboardLayout;
    use crate::macros::{Macro, MacroAction};

    // Presets

    fn pressed_keys(value: &Macro) -> Vec<&str> {
        value
            .actions
            .iter()
            .filter_map(|action| match action {
                MacroAction::Press(key) => Some(key.as_str()),
                _ => None,
            })
            .collect()
    }

    fn preset(name: &str) -> Preset {
        PRESETS
            .iter()
            .find(|(known, _)| *known == name)
            .map(|&(_, preset)| preset)
            .unwrap()
    }

    #[test]
    fn presets_use_position_names_known_to_the_firmware() {
        for layout in KeyboardLayout::all() {
            for (name, preset) in PRESETS {
                let mut migrated = preset.to_macro(layout);
                migrated.migrate_keys();
                assert_eq!(migrated, preset.to_macro(layout), "{name}");
                for action in preset.to_macro(layout).actions {
                    if let MacroAction::Press(key) | MacroAction::Release(key) = action {
                        assert!(
                            flexpad_shared::keys::key_from_name(&key).is_some(),
                            "{name}: {key}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn presets_press_the_letters_of_the_keyboard_layout() {
        let french = KeyboardLayout::from_name("fr").unwrap();

        assert_eq!(
            pressed_keys(&preset(texts::PRESET_SELECT_ALL).to_macro(french)),
            ["ControlLeft", "KeyQ"]
        );
        assert_eq!(
            pressed_keys(&preset(texts::PRESET_CLOSE_TAB).to_macro(french)),
            ["ControlLeft", "KeyZ"]
        );
        assert_eq!(
            pressed_keys(&preset(texts::PRESET_COPY).to_macro(french)),
            ["ControlLeft", "KeyC"]
        );
        assert_eq!(
            pressed_keys(&preset(texts::PRESET_EMOJI_PICKER).to_macro(french)),
            ["MetaLeft", "Period"]
        );
        assert_eq!(
            pressed_keys(&preset(texts::PRESET_SELECT_ALL).to_macro(KeyboardLayout::default())),
            ["ControlLeft", "KeyA"]
        );
    }
}
