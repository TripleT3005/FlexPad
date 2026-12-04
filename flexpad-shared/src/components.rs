// Constants

// ESP32-S3 GPIOs without the strapping pins (0, 3, 45, 46), USB (19, 20), UART0 (43, 44) and the
// pins that flash and PSRAM use (26-37).
pub const INPUT_PINS: [u8; 25] = [
    1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 21, 38, 39, 40, 41, 42, 47, 48,
];

// Types

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub id: &'static str,
    pub pins: &'static [&'static str],
    pub functions: &'static [&'static str],
    pub parameters: &'static [&'static str],
}

// Names

pub mod pins {
    pub const SWITCH: &str = "switch";
    pub const A: &str = "a";
    pub const B: &str = "b";
}

pub mod functions {
    pub const PRESS: &str = "press";
    pub const LONG_PRESS: &str = "long_press";
    pub const TURN_RIGHT: &str = "turn_right";
    pub const TURN_LEFT: &str = "turn_left";
    pub const ON: &str = "on";
    pub const OFF: &str = "off";
}

pub mod parameters {
    pub const DEBOUNCE_MS: &str = "debounce_ms";
    pub const STEPS_PER_DETENT: &str = "steps_per_detent";
    pub const REVERSE: &str = "reverse";
    pub const LONG_PRESS_MS: &str = "long_press_ms";
    pub const REPEAT: &str = "repeat";
    pub const REPEAT_DELAY_MS: &str = "repeat_delay_ms";
    pub const REPEAT_INTERVAL_MS: &str = "repeat_interval_ms";
}

// Limits

pub mod limits {
    pub const DEFAULT_DEBOUNCE_MS: u8 = 10;
    pub const MAX_DEBOUNCE_MS: u8 = 200;
    pub const DEFAULT_STEPS_PER_DETENT: u8 = 4;
    pub const STEPS_PER_DETENT: [u8; 3] = [1, 2, 4];
    pub const DEFAULT_LONG_PRESS_MS: u16 = 500;
    pub const MIN_LONG_PRESS_MS: u16 = 200;
    pub const MAX_LONG_PRESS_MS: u16 = 2000;
    pub const DEFAULT_REPEAT_DELAY_MS: u16 = 500;
    pub const MIN_REPEAT_DELAY_MS: u16 = 100;
    pub const MAX_REPEAT_DELAY_MS: u16 = 2000;
    pub const DEFAULT_REPEAT_INTERVAL_MS: u16 = 100;
    pub const MIN_REPEAT_INTERVAL_MS: u16 = 20;
    pub const MAX_REPEAT_INTERVAL_MS: u16 = 1000;

    const _: () = {
        assert!(DEFAULT_DEBOUNCE_MS <= MAX_DEBOUNCE_MS);
        assert!(MIN_LONG_PRESS_MS <= DEFAULT_LONG_PRESS_MS);
        assert!(DEFAULT_LONG_PRESS_MS <= MAX_LONG_PRESS_MS);
        assert!(MIN_REPEAT_DELAY_MS <= DEFAULT_REPEAT_DELAY_MS);
        assert!(DEFAULT_REPEAT_DELAY_MS <= MAX_REPEAT_DELAY_MS);
        assert!(MIN_REPEAT_INTERVAL_MS <= DEFAULT_REPEAT_INTERVAL_MS);
        assert!(DEFAULT_REPEAT_INTERVAL_MS <= MAX_REPEAT_INTERVAL_MS);
        let mut index = 0;
        let mut found = false;
        while index < STEPS_PER_DETENT.len() {
            found |= STEPS_PER_DETENT[index] == DEFAULT_STEPS_PER_DETENT;
            index += 1;
        }
        assert!(found);
    };
}

// Kinds

const PRESS_PARAMETERS: [&str; 5] = [
    parameters::DEBOUNCE_MS,
    parameters::LONG_PRESS_MS,
    parameters::REPEAT,
    parameters::REPEAT_DELAY_MS,
    parameters::REPEAT_INTERVAL_MS,
];

pub const BUTTON: Kind = Kind {
    id: "button",
    pins: &[pins::SWITCH],
    functions: &[functions::PRESS, functions::LONG_PRESS],
    parameters: &PRESS_PARAMETERS,
};

pub const ENCODER: Kind = Kind {
    id: "encoder",
    pins: &[pins::A, pins::B, pins::SWITCH],
    functions: &[
        functions::TURN_RIGHT,
        functions::TURN_LEFT,
        functions::PRESS,
        functions::LONG_PRESS,
    ],
    parameters: &[
        parameters::STEPS_PER_DETENT,
        parameters::REVERSE,
        parameters::DEBOUNCE_MS,
        parameters::LONG_PRESS_MS,
        parameters::REPEAT,
        parameters::REPEAT_DELAY_MS,
        parameters::REPEAT_INTERVAL_MS,
    ],
};

pub const SWITCH: Kind = Kind {
    id: "switch",
    pins: &[pins::SWITCH],
    functions: &[functions::ON, functions::OFF],
    parameters: &[parameters::DEBOUNCE_MS],
};

pub const KINDS: [Kind; 3] = [BUTTON, ENCODER, SWITCH];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_have_unique_names() {
        for kind in KINDS {
            for names in [kind.pins, kind.functions, kind.parameters] {
                for (index, name) in names.iter().enumerate() {
                    assert!(!names[..index].contains(name), "{} {name}", kind.id);
                }
            }
        }
        for (index, kind) in KINDS.iter().enumerate() {
            assert!(KINDS[..index].iter().all(|other| other.id != kind.id));
        }
    }
}
