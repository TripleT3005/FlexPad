use super::*;

use crate::buttons::Debouncer;
use crate::macros::Action;
use flexpad_shared::components::limits::{
    DEFAULT_LONG_PRESS_MS, DEFAULT_REPEAT_DELAY_MS, DEFAULT_REPEAT_INTERVAL_MS,
};
use flexpad_shared::keys::Key;

fn parse(json: &str) -> Result<Bindings, ConfigError> {
    let mut bindings = Bindings::new();
    parse_config(json.as_bytes(), &mut bindings).map(|_| bindings)
}

fn decoded(code: Option<&[u8]>) -> Option<Vec<Action<'_>>> {
    code.map(|code| macros::actions(code).collect())
}

const COPY: [Action<'static>; 5] = [
    Action::Press(Key::Modifier(0x01)),
    Action::Press(Key::Usage(0x06)),
    Action::Delay(50),
    Action::Release(Key::Usage(0x06)),
    Action::Release(Key::Modifier(0x01)),
];
const VOLUME_UP: Action<'static> = Action::Media(0x00E9);
const VOLUME_DOWN: Action<'static> = Action::Media(0x00EA);
const MUTE: Action<'static> = Action::Media(0x00E2);

// Format 2

const PROFILE: &str = r#"{
    "format": 2,
    "profile_name": "Desk",
    "tiles": [
        {
            "id": "tile_1",
            "display_name": "Copy",
            "component": "button",
            "kind": "button",
            "pins": { "switch": 4 },
            "parameters": { "debounce_ms": 25 },
            "functions": { "press": { "actions": [
                { "press": "ControlLeft" }, { "press": "KeyC" }, { "delay": 50 },
                { "release": "KeyC" }, { "release": "ControlLeft" }
            ] } },
            "x": 50.0,
            "y": 120.5
        },
        {
            "id": "tile_2",
            "display_name": "Volume",
            "component": "ec11",
            "kind": "encoder",
            "pins": { "a": 15, "b": 16, "switch": 17 },
            "parameters": { "steps_per_detent": 4, "reverse": true, "debounce_ms": 15, "future": [1, 2] },
            "functions": {
                "turn_right": { "actions": [{ "media": "vol_up" }] },
                "turn_left": { "actions": [{ "media": "vol_down" }] },
                "press": { "actions": [{ "media": "mute" }] }
            },
            "x": 200,
            "y": -3e1
        }
    ]
}"#;

#[test]
fn reads_buttons_and_encoders() {
    let bindings = parse(PROFILE).unwrap();
    let layout = bindings.layout();

    assert_eq!(layout.role(4), PinRole::Button { debounce_ms: 25 });
    assert_eq!(layout.role(15), PinRole::EncoderA(0));
    assert_eq!(layout.role(16), PinRole::EncoderB(0));
    assert_eq!(layout.role(17), PinRole::Button { debounce_ms: 15 });
    assert_eq!(layout.role(5), PinRole::Unused);
    assert_eq!(
        layout.encoders(),
        &[EncoderSetup {
            a: 15,
            b: 16,
            steps_per_detent: 4,
            reverse: true
        }]
    );
}

#[test]
fn maps_functions_to_triggers() {
    let bindings = parse(PROFILE).unwrap();

    assert_eq!(bindings.len(), 4);
    assert_eq!(
        decoded(bindings.macro_for(Trigger::Press(4))),
        Some(COPY.to_vec())
    );
    assert_eq!(
        decoded(bindings.macro_for(Trigger::Turn(0, Direction::Right))),
        Some(vec![VOLUME_UP])
    );
    assert_eq!(
        decoded(bindings.macro_for(Trigger::Turn(0, Direction::Left))),
        Some(vec![VOLUME_DOWN])
    );
    assert_eq!(
        decoded(bindings.macro_for(Trigger::Press(17))),
        Some(vec![MUTE])
    );
    assert_eq!(bindings.macro_for(Trigger::Press(15)), None);
}

const SWITCH_PROFILE: &str = r#"{"format":2,"tiles":[{"kind":"switch","pins":{"switch":5},"parameters":{"debounce_ms":30},"functions":{"on":{"actions":[{"media":"mute"}]},"off":{"actions":[{"media":"vol_up"}]}}}]}"#;

#[test]
fn reads_switches() {
    let bindings = parse(SWITCH_PROFILE).unwrap();

    assert_eq!(
        bindings.layout().role(5),
        PinRole::Switch { debounce_ms: 30 }
    );
    assert_eq!(bindings.len(), 2);
    assert_eq!(
        decoded(bindings.macro_for(Trigger::SwitchOn(5))),
        Some(vec![MUTE])
    );
    assert_eq!(
        decoded(bindings.macro_for(Trigger::SwitchOff(5))),
        Some(vec![VOLUME_UP])
    );
    assert_eq!(bindings.macro_for(Trigger::Press(5)), None);
}

#[test]
fn switches_use_defaults_and_may_have_one_function() {
    let bindings = parse(
        r#"{"format":2,"tiles":[{"kind":"switch","pins":{"switch":6},"functions":{"off":"MEDIA:mute"}}]}"#,
    )
    .unwrap();

    assert_eq!(
        bindings.layout().role(6),
        PinRole::Switch {
            debounce_ms: DEFAULT_DEBOUNCE_MS
        }
    );
    assert_eq!(bindings.macro_for(Trigger::SwitchOn(6)), None);
    assert_eq!(
        decoded(bindings.macro_for(Trigger::SwitchOff(6))),
        Some(vec![MUTE])
    );
}

#[test]
fn edges_become_triggers_by_role() {
    let button = PinRole::Button { debounce_ms: 10 };
    let switch = PinRole::Switch { debounce_ms: 10 };

    assert_eq!(button.trigger(4, Edge::Pressed), None);
    assert_eq!(button.trigger(4, Edge::Released), None);
    assert_eq!(switch.trigger(5, Edge::Pressed), Some(Trigger::SwitchOn(5)));
    assert_eq!(
        switch.trigger(5, Edge::Released),
        Some(Trigger::SwitchOff(5))
    );
    assert_eq!(PinRole::Unused.trigger(6, Edge::Pressed), None);
    assert_eq!(PinRole::EncoderA(0).trigger(15, Edge::Pressed), None);
}

#[test]
fn roles_choose_their_debounce_time() {
    assert_eq!(PinRole::Switch { debounce_ms: 30 }.debounce_ms(), Some(30));
    assert_eq!(PinRole::Button { debounce_ms: 5 }.debounce_ms(), Some(5));
    assert_eq!(PinRole::Unused.debounce_ms(), Some(DEFAULT_DEBOUNCE_MS));
    assert_eq!(PinRole::EncoderB(0).debounce_ms(), None);
}

#[test]
fn switch_state_at_start_runs_no_macro() {
    let role = parse(SWITCH_PROFILE).unwrap().layout().role(5);
    let mut debouncer = Debouncer::new(true, role.debounce_ms().unwrap());

    let triggers: Vec<Trigger> = [true; 50]
        .into_iter()
        .chain([false; 50])
        .chain([true; 50])
        .filter_map(|raw| debouncer.update(raw))
        .filter_map(|edge| role.trigger(5, edge))
        .collect();

    assert_eq!(triggers, [Trigger::SwitchOff(5), Trigger::SwitchOn(5)]);
}

#[test]
fn supports_two_macros_on_every_pin() {
    let tiles: Vec<String> = INPUT_PINS
        .iter()
        .map(|pin| format!(r#"{{"kind":"switch","pins":{{"switch":{pin}}},"functions":{{"on":"P:a","off":"P:b"}}}}"#))
        .collect();
    let json = format!(r#"{{"format":2,"tiles":[{}]}}"#, tiles.join(","));

    assert_eq!(parse(&json).unwrap().len(), INPUT_PINS.len() * 2);
}

#[test]
fn rejects_duplicate_functions_and_roles() {
    let cases = [
        (
            r#"{"tiles":[{"kind":"button","pins":{"switch":4},"functions":{"press":"P:a","press":"P:b"}}]}"#,
            ConfigError::DuplicateFunction,
        ),
        (
            r#"{"tiles":[{"kind":"switch","pins":{"switch":4},"functions":{"on":"P:a","on":"P:b"}}]}"#,
            ConfigError::DuplicateFunction,
        ),
        (
            r#"{"tiles":[{"kind":"encoder","pins":{"a":15,"b":16},"functions":{"turn_left":"P:a","turn_left":"P:b"}}]}"#,
            ConfigError::DuplicateFunction,
        ),
        (
            r#"{"tiles":[{"kind":"button","pins":{"switch":4,"switch":5}}]}"#,
            ConfigError::DuplicateRole,
        ),
    ];

    for (json, error) in cases {
        assert_eq!(parse(json).err(), Some(error), "{json}");
    }
}

#[test]
fn rejects_four_press_functions_on_every_pin() {
    let tiles: Vec<String> = INPUT_PINS
        .iter()
        .map(|pin| format!(r#"{{"kind":"button","pins":{{"switch":{pin}}},"functions":{{"press":"P:a","press":"P:b","press":"P:c","press":"P:d"}}}}"#))
        .collect();
    let json = format!(r#"{{"format":2,"tiles":[{}]}}"#, tiles.join(","));

    assert_eq!(parse(&json).err(), Some(ConfigError::DuplicateFunction));
}

#[test]
fn rejects_more_macros_than_entries() {
    let mut bindings = Bindings::new();
    let value = FunctionValue::Object(br#"{"actions":[{"press":"KeyA"}]}"#);
    for _ in 0..MAX_MACROS {
        bindings
            .add_macro(Some(Trigger::Press(4)), value, 4)
            .unwrap();
    }

    assert_eq!(
        bindings.add_macro(Some(Trigger::Press(4)), value, 4),
        Err(ConfigError::MacrosTooLarge)
    );
    assert_eq!(bindings.len(), MAX_MACROS);
}

#[test]
fn keeps_commas_and_escapes_in_text() {
    let bindings = parse(
        r#"{"format":2,"tiles":[{"kind":"button","pins":{"switch":7},"functions":{"press":{"actions":[{"text":"Hallo, Welt\n\"C:\\neu\""}]}}}]}"#,
    )
    .unwrap();

    assert_eq!(
        decoded(bindings.macro_for_pin(7)),
        Some(vec![Action::Text("Hallo, Welt\n\"C:\\neu\"")])
    );
}

#[test]
fn still_reads_macro_strings_in_format_2() {
    let bindings = parse(
        r#"{"format":2,"tiles":[{"kind":"button","pins":{"switch":4},"functions":{"press":"P:lctrl,P:c,D:50,R:c,R:lctrl"}}]}"#,
    )
    .unwrap();

    assert_eq!(decoded(bindings.macro_for_pin(4)), Some(COPY.to_vec()));
}

#[test]
fn rejects_macros_that_do_not_fit_the_queue() {
    let text = "x".repeat(MAX_MACRO_SIZE);
    let json = format!(
        r#"{{"format":2,"tiles":[{{"kind":"button","pins":{{"switch":4}},"functions":{{"press":{{"actions":[{{"text":"{text}"}}]}}}}}}]}}"#
    );

    assert_eq!(parse(&json).err(), Some(ConfigError::MacroTooLarge(4)));
}

#[test]
fn uses_defaults_for_missing_parameters() {
    let bindings = parse(
        r#"{"format":2,"tiles":[
            {"kind":"button","pins":{"switch":4},"functions":{"press":"P:a"}},
            {"kind":"encoder","pins":{"a":15,"b":16},"functions":{}}
        ]}"#,
    )
    .unwrap();

    assert_eq!(
        bindings.layout().role(4),
        PinRole::Button {
            debounce_ms: DEFAULT_DEBOUNCE_MS
        }
    );
    assert_eq!(
        bindings.layout().encoders()[0].steps_per_detent,
        DEFAULT_STEPS_PER_DETENT
    );
    assert!(!bindings.layout().encoders()[0].reverse);
}

#[test]
fn unassigned_pins_are_allowed() {
    let bindings = parse(
        r#"{"format":2,"tiles":[
            {"kind":"button","pins":{},"functions":{"press":"P:a"}},
            {"kind":"encoder","pins":{"a":15},"functions":{"turn_right":"P:b"}}
        ]}"#,
    )
    .unwrap();

    assert!(bindings.is_empty());
    assert!(bindings.layout().encoders().is_empty());
    assert_eq!(bindings.layout().role(15), PinRole::Unused);
}

#[test]
fn empty_macros_are_not_stored() {
    let bindings = parse(
        r#"{"format":2,"tiles":[{"kind":"button","pins":{"switch":4},"functions":{"press":""}}]}"#,
    )
    .unwrap();

    assert!(bindings.is_empty());
    assert_eq!(
        bindings.layout().role(4),
        PinRole::Button { debounce_ms: 10 }
    );
}

#[test]
fn rejects_invalid_format_2_tiles() {
    let cases = [
        (r#"{"format":3}"#, ConfigError::UnsupportedFormat),
        (r#"{"format":"2"}"#, ConfigError::UnsupportedFormat),
        (
            r#"{"tiles":[{"kind":"joystick"}]}"#,
            ConfigError::UnknownKind,
        ),
        (
            r#"{"tiles":[{"kind":"button","pins":{"a":4}}]}"#,
            ConfigError::UnknownRole,
        ),
        (
            r#"{"tiles":[{"kind":"button","functions":{"turn_right":"P:a"}}]}"#,
            ConfigError::UnknownFunction,
        ),
        (
            r#"{"tiles":[{"kind":"button","pins":{"switch":4},"parameters":{"debounce_ms":201}}]}"#,
            ConfigError::InvalidParameter("debounce_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"encoder","parameters":{"steps_per_detent":3}}]}"#,
            ConfigError::InvalidParameter("steps_per_detent"),
        ),
        (
            r#"{"tiles":[{"kind":"encoder","parameters":{"reverse":"yes"}}]}"#,
            ConfigError::InvalidParameter("reverse"),
        ),
        (
            r#"{"tiles":[{"kind":"encoder","pins":{"a":15,"b":15}}]}"#,
            ConfigError::DuplicatePin(15),
        ),
        (
            r#"{"tiles":[{"kind":"button","pins":{"switch":15}},{"kind":"encoder","pins":{"a":15,"b":16}}]}"#,
            ConfigError::DuplicatePin(15),
        ),
        (
            r#"{"tiles":[{"kind":"encoder","pins":{"a":35,"b":16}}]}"#,
            ConfigError::UnusablePin(35),
        ),
        (
            r#"{"tiles":[{"kind":"encoder","pins":{"a":15,"b":16},"functions":{"turn_left":"P:hyper"}}]}"#,
            ConfigError::InvalidMacro(15),
        ),
        (
            r#"{"tiles":[{"kind":"button","pins":{},"functions":{"press":"P:hyper"}}]}"#,
            ConfigError::InvalidMacro(0),
        ),
        (
            r#"{"tiles":[{"kind":"button","pins":{"switch":4},"functions":{"press":{"actions":[{"press":"hyper"}]}}}]}"#,
            ConfigError::InvalidMacro(4),
        ),
        (
            r#"{"tiles":[{"kind":"switch","functions":{"press":"P:a"}}]}"#,
            ConfigError::UnknownFunction,
        ),
        (
            r#"{"tiles":[{"kind":"switch","pins":{"a":4}}]}"#,
            ConfigError::UnknownRole,
        ),
        (
            r#"{"tiles":[{"kind":"switch","pins":{"switch":4},"parameters":{"debounce_ms":201}}]}"#,
            ConfigError::InvalidParameter("debounce_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"switch","pins":{"switch":4},"functions":{"off":"P:hyper"}}]}"#,
            ConfigError::InvalidMacro(4),
        ),
        (
            r#"{"tiles":[{"kind":"button","pins":{"switch":4}},{"kind":"switch","pins":{"switch":4}}]}"#,
            ConfigError::DuplicatePin(4),
        ),
        (
            r#"{"tiles":[{"kind":"button","functions":{"press":5}}]}"#,
            ConfigError::InvalidStructure("function"),
        ),
        (
            r#"{"tiles":[{"kind":"button","parameters":{"long_press_ms":199}}]}"#,
            ConfigError::InvalidParameter("long_press_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"button","parameters":{"long_press_ms":2001}}]}"#,
            ConfigError::InvalidParameter("long_press_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"encoder","parameters":{"long_press_ms":"500"}}]}"#,
            ConfigError::InvalidParameter("long_press_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"button","parameters":{"repeat":1}}]}"#,
            ConfigError::InvalidParameter("repeat"),
        ),
        (
            r#"{"tiles":[{"kind":"button","parameters":{"repeat_delay_ms":99}}]}"#,
            ConfigError::InvalidParameter("repeat_delay_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"button","parameters":{"repeat_delay_ms":-500}}]}"#,
            ConfigError::InvalidParameter("repeat_delay_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"button","parameters":{"repeat_interval_ms":1001}}]}"#,
            ConfigError::InvalidParameter("repeat_interval_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"button","parameters":{"repeat_interval_ms":100000}}]}"#,
            ConfigError::InvalidParameter("repeat_interval_ms"),
        ),
        (
            r#"{"tiles":[{"kind":"switch","functions":{"long_press":"P:a"}}]}"#,
            ConfigError::UnknownFunction,
        ),
    ];
    for (json, expected) in cases {
        assert_eq!(parse(json).err(), Some(expected), "{json}");
    }
}

#[test]
fn supports_one_encoder_per_two_pins() {
    let tiles: Vec<String> = INPUT_PINS
        .chunks(2)
        .filter(|pair| pair.len() == 2)
        .map(|pair| format!(r#"{{"kind":"encoder","pins":{{"a":{},"b":{}}},"functions":{{"turn_right":"P:a","turn_left":"P:b"}}}}"#, pair[0], pair[1]))
        .collect();
    let json = format!(r#"{{"format":2,"tiles":[{}]}}"#, tiles.join(","));

    let bindings = parse(&json).unwrap();

    assert_eq!(bindings.layout().encoders().len(), MAX_ENCODERS);
    assert_eq!(bindings.len(), MAX_ENCODERS * 2);
}

#[test]
fn reads_the_keyboard_layout() {
    assert_eq!(
        parse(r#"{"format":2,"keyboard_layout":"de","tiles":[]}"#)
            .unwrap()
            .keyboard_layout(),
        KeyboardLayout::from_name("de").unwrap()
    );
    assert_eq!(
        parse(r#"{"format":2,"tiles":[]}"#)
            .unwrap()
            .keyboard_layout(),
        KeyboardLayout::DEFAULT
    );
    assert_eq!(
        parse(r#"{"format":2,"keyboard_layout":"de-CH","tiles":[]}"#)
            .unwrap()
            .keyboard_layout()
            .code(),
        "de-CH"
    );
    assert_eq!(
        parse(r#"{"keyboard_layout":"xx"}"#).err(),
        Some(ConfigError::UnknownLayout)
    );
    assert_eq!(
        parse(r#"{"keyboard_layout":5}"#).err(),
        Some(ConfigError::UnknownLayout)
    );
}

// Format 1

const LEGACY_PROFILE: &str = r#"{
    "profile_name": "Default_Profile",
    "tiles": [
        {
            "id": "tile_1",
            "tile_type": "Button",
            "functions": { "button": { "pin": "4", "macro_str": "P:lctrl,P:c,D:50,R:c,R:lctrl" } },
            "x": 50.0,
            "y": 120.5
        },
        {
            "id": "tile_2",
            "tile_type": "EC11",
            "functions": {
                "push": { "pin": "17", "macro_str": "MEDIA:mute" },
                "rot_a": { "pin": "15", "macro_str": "MEDIA:vol_up" },
                "rot_b": { "pin": "", "macro_str": "" }
            }
        }
    ]
}"#;

#[test]
fn reads_format_1_slots_as_buttons() {
    let bindings = parse(LEGACY_PROFILE).unwrap();

    assert_eq!(bindings.len(), 3);
    assert_eq!(decoded(bindings.macro_for_pin(4)), Some(COPY.to_vec()));
    assert_eq!(decoded(bindings.macro_for_pin(17)), Some(vec![MUTE]));
    assert_eq!(decoded(bindings.macro_for_pin(15)), Some(vec![VOLUME_UP]));
    assert_eq!(
        bindings.layout().role(15),
        PinRole::Button {
            debounce_ms: DEFAULT_DEBOUNCE_MS
        }
    );
}

#[test]
fn reads_legacy_arduino_format() {
    let bindings =
        parse(r#"{"pins":{"15":"MEDIA:mute","5":"P:ctrl,P:c,D:20,R:c,R:ctrl"}}"#).unwrap();

    assert_eq!(decoded(bindings.macro_for_pin(15)), Some(vec![MUTE]));
    assert_eq!(
        decoded(bindings.macro_for_pin(5)).map(|actions| actions.len()),
        Some(5)
    );
}

#[test]
fn accepts_empty_configs() {
    assert!(parse("{}").unwrap().is_empty());
    assert!(
        parse(r#"{"profile_name":"x","tiles":[]}"#)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn accepts_numeric_pins_and_escaped_macros() {
    let bindings =
        parse(r#"{"tiles":[{"functions":{"b":{"pin":6,"macro_str":"P:KeyA,R:KeyA"}}}]}"#).unwrap();

    assert_eq!(
        decoded(bindings.macro_for_pin(6)),
        Some(vec![
            Action::Press(Key::Usage(0x04)),
            Action::Release(Key::Usage(0x04))
        ])
    );
}

#[test]
fn reads_text_in_macro_strings() {
    let bindings = parse(
        r#"{"format":2,"tiles":[{"kind":"button","pins":{"switch":7},"functions":{"press":"TEXT:Hallo Welt"}}]}"#,
    );

    assert_eq!(
        decoded(bindings.unwrap().macro_for_pin(7)),
        Some(vec![Action::Text("Hallo Welt")])
    );
}

#[test]
fn rejects_unescaped_commas_in_text() {
    let bindings =
        parse(r#"{"tiles":[{"functions":{"b":{"pin":"7","macro_str":"TEXT:Hallo, Welt"}}}]}"#);

    assert_eq!(bindings.err(), Some(ConfigError::InvalidMacro(7)));
}

// Errors

#[test]
fn rejects_invalid_configs() {
    let cases = [
        ("", ConfigError::InvalidStructure("root")),
        ("[]", ConfigError::InvalidStructure("root")),
        (r#"{"tiles":{}}"#, ConfigError::InvalidStructure("tiles")),
        (r#"{"tiles":[1]}"#, ConfigError::InvalidStructure("tile")),
        (
            r#"{"tiles":[{"functions":[]}]}"#,
            ConfigError::InvalidStructure("functions"),
        ),
        (
            r#"{"tiles":[{"functions":{"b":{"pin":"35","macro_str":""}}}]}"#,
            ConfigError::UnusablePin(35),
        ),
        (
            r#"{"tiles":[{"functions":{"b":{"pin":"x4","macro_str":""}}}]}"#,
            ConfigError::InvalidPin,
        ),
        (
            r#"{"tiles":[{"functions":{"b":{"pin":"999","macro_str":""}}}]}"#,
            ConfigError::InvalidPin,
        ),
        (
            r#"{"tiles":[{"functions":{"a":{"pin":"4","macro_str":""},"b":{"pin":"4","macro_str":""}}}]}"#,
            ConfigError::DuplicatePin(4),
        ),
        (
            r#"{"tiles":[{"functions":{"b":{"pin":"4","macro_str":"P:hyper"}}}]}"#,
            ConfigError::InvalidMacro(4),
        ),
        (r#"{"pins":{"99":"P:a"}}"#, ConfigError::UnusablePin(99)),
    ];
    for (json, expected) in cases {
        assert_eq!(parse(json).err(), Some(expected), "{json}");
    }
}

#[test]
fn rejects_truncated_json() {
    let truncated = &PROFILE[..PROFILE.len() / 2];

    assert!(matches!(parse(truncated), Err(ConfigError::InvalidJson(_))));
}

#[test]
fn rejects_oversized_configs() {
    let large = format!(r#"{{"profile_name":"{}"}}"#, "x".repeat(MAX_CONFIG_SIZE));

    assert_eq!(parse(&large).err(), Some(ConfigError::TooLarge));
}

#[test]
fn failed_parse_leaves_no_bindings() {
    let mut bindings = Bindings::new();
    parse_config(PROFILE.as_bytes(), &mut bindings).unwrap();

    let result = parse_config(
        br#"{"tiles":[{"kind":"button","pins":{"switch":35}}]}"#,
        &mut bindings,
    );

    assert!(result.is_err());
    assert!(bindings.is_empty());
    assert!(bindings.layout().encoders().is_empty());
}

// Long press and repeat

#[test]
fn buttons_press_instantly_by_default() {
    let bindings = parse(PROFILE).unwrap();

    assert_eq!(bindings.layout().press_mode(4), PressMode::Instant);
    assert_eq!(bindings.layout().press_mode(17), PressMode::Instant);
    assert_eq!(bindings.layout().press_mode(5), PressMode::Instant);
}

#[test]
fn long_press_macros_switch_to_long_press() {
    let bindings = parse(
        r#"{"format":2,"tiles":[
            {"kind":"button","pins":{"switch":4},"parameters":{"long_press_ms":800,"repeat":true},
             "functions":{"press":"P:a","long_press":{"actions":[{"media":"mute"}]}}},
            {"kind":"encoder","pins":{"a":15,"b":16,"switch":17},
             "functions":{"press":"P:a","long_press":"MEDIA:vol_up"}}
        ]}"#,
    )
    .unwrap();
    let layout = bindings.layout();

    assert_eq!(layout.press_mode(4), PressMode::LongPress { after_ms: 800 });
    assert_eq!(
        layout.press_mode(17),
        PressMode::LongPress {
            after_ms: DEFAULT_LONG_PRESS_MS
        }
    );
    assert_eq!(
        decoded(bindings.macro_for(Trigger::LongPress(4))),
        Some(vec![MUTE])
    );
    assert_eq!(
        decoded(bindings.macro_for(Trigger::LongPress(17))),
        Some(vec![VOLUME_UP])
    );
    assert!(bindings.macro_for(Trigger::Press(4)).is_some());
}

#[test]
fn empty_long_press_macros_keep_the_instant_press() {
    let bindings = parse(
        r#"{"format":2,"tiles":[{"kind":"button","pins":{"switch":4},
            "functions":{"press":"P:a","long_press":{"actions":[]}}}]}"#,
    )
    .unwrap();

    assert_eq!(bindings.layout().press_mode(4), PressMode::Instant);
    assert_eq!(bindings.macro_for(Trigger::LongPress(4)), None);
}

#[test]
fn repeat_needs_the_flag_and_reads_its_times() {
    let bindings = parse(
        r#"{"format":2,"tiles":[
            {"kind":"button","pins":{"switch":4},"parameters":{"repeat":true,"repeat_delay_ms":300,"repeat_interval_ms":50},"functions":{"press":"P:a"}},
            {"kind":"button","pins":{"switch":5},"parameters":{"repeat":true},"functions":{"press":"P:a"}},
            {"kind":"button","pins":{"switch":6},"parameters":{"repeat":false,"repeat_delay_ms":300},"functions":{"press":"P:a"}}
        ]}"#,
    )
    .unwrap();
    let layout = bindings.layout();

    assert_eq!(
        layout.press_mode(4),
        PressMode::Repeat {
            delay_ms: 300,
            interval_ms: 50
        }
    );
    assert_eq!(
        layout.press_mode(5),
        PressMode::Repeat {
            delay_ms: DEFAULT_REPEAT_DELAY_MS,
            interval_ms: DEFAULT_REPEAT_INTERVAL_MS
        }
    );
    assert_eq!(layout.press_mode(6), PressMode::Instant);
}

#[test]
fn press_actions_become_triggers() {
    assert_eq!(Trigger::for_press(4, PressAction::Short), Trigger::Press(4));
    assert_eq!(
        Trigger::for_press(4, PressAction::Repeat),
        Trigger::Press(4)
    );
    assert_eq!(
        Trigger::for_press(4, PressAction::Long),
        Trigger::LongPress(4)
    );
}

#[test]
fn encoders_fit_four_functions() {
    let bindings = parse(
        r#"{"format":2,"tiles":[{"kind":"encoder","pins":{"a":15,"b":16,"switch":17},
            "functions":{"turn_right":"P:a","turn_left":"P:b","press":"P:c","long_press":"P:d"}}]}"#,
    )
    .unwrap();

    assert_eq!(bindings.len(), 4);
}

#[test]
fn errors_have_protocol_text() {
    assert_eq!(ConfigError::InvalidJson(12).to_string(), "invalid_json:12");
    assert_eq!(ConfigError::UnusablePin(35).to_string(), "unusable_pin:35");
    assert_eq!(
        ConfigError::DuplicateFunction.to_string(),
        "duplicate_function"
    );
    assert_eq!(ConfigError::DuplicateRole.to_string(), "duplicate_role");
    assert_eq!(
        ConfigError::InvalidParameter("debounce_ms").to_string(),
        "invalid_parameter:debounce_ms"
    );
}
