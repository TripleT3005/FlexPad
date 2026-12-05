use core::fmt::{self, Display};

use crate::buttons::Edge;
use crate::encoder::Direction;
use crate::json::JsonError;
use crate::macros::{self, MAX_MACRO_SIZE, MacroError, MacroWriter};
use crate::press::{PressAction, PressMode};
use flexpad_shared::components::limits::{DEFAULT_DEBOUNCE_MS, DEFAULT_STEPS_PER_DETENT};
use flexpad_shared::layouts::KeyboardLayout;

mod parse;
#[cfg(test)]
mod tests;

pub use parse::parse_config;
use parse::{FunctionValue, Tile};

// Constants

pub use flexpad_shared::components::INPUT_PINS;
pub use flexpad_shared::protocol::MAX_CONFIG_SIZE;
pub const MACRO_STORAGE_SIZE: usize = 8 * 1024;
pub const MAX_ENCODERS: usize = INPUT_PINS.len() / 2;
pub const SUPPORTED_FORMAT: u8 = 2;
const MAX_MACROS: usize = INPUT_PINS.len() * 2;
const MAX_TILE_ENTRIES: usize = 4;

// Errors

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    TooLarge,
    InvalidJson(usize),
    InvalidStructure(&'static str),
    UnsupportedFormat,
    UnknownLayout,
    UnknownKind,
    UnknownRole,
    UnknownFunction,
    DuplicateRole,
    DuplicateFunction,
    InvalidParameter(&'static str),
    InvalidPin,
    UnusablePin(u8),
    DuplicatePin(u8),
    InvalidMacro(u8),
    MacroTooLarge(u8),
    MacrosTooLarge,
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::TooLarge => f.write_str("too_large"),
            ConfigError::InvalidJson(position) => write!(f, "invalid_json:{position}"),
            ConfigError::InvalidStructure(what) => write!(f, "invalid_structure:{what}"),
            ConfigError::UnsupportedFormat => f.write_str("unsupported_format"),
            ConfigError::UnknownLayout => f.write_str("unknown_layout"),
            ConfigError::UnknownKind => f.write_str("unknown_kind"),
            ConfigError::UnknownRole => f.write_str("unknown_role"),
            ConfigError::UnknownFunction => f.write_str("unknown_function"),
            ConfigError::DuplicateRole => f.write_str("duplicate_role"),
            ConfigError::DuplicateFunction => f.write_str("duplicate_function"),
            ConfigError::InvalidParameter(name) => write!(f, "invalid_parameter:{name}"),
            ConfigError::InvalidPin => f.write_str("invalid_pin"),
            ConfigError::UnusablePin(pin) => write!(f, "unusable_pin:{pin}"),
            ConfigError::DuplicatePin(pin) => write!(f, "duplicate_pin:{pin}"),
            ConfigError::InvalidMacro(pin) => write!(f, "invalid_macro:{pin}"),
            ConfigError::MacroTooLarge(pin) => write!(f, "macro_too_large:{pin}"),
            ConfigError::MacrosTooLarge => f.write_str("macros_too_large"),
        }
    }
}

impl From<JsonError> for ConfigError {
    fn from(error: JsonError) -> Self {
        ConfigError::InvalidJson(error.position)
    }
}

// Layout

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinRole {
    Unused,
    Button { debounce_ms: u8 },
    Switch { debounce_ms: u8 },
    EncoderA(u8),
    EncoderB(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderSetup {
    pub a: u8,
    pub b: u8,
    pub steps_per_detent: u8,
    pub reverse: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub roles: [PinRole; INPUT_PINS.len()],
    pub presses: [PressMode; INPUT_PINS.len()],
    pub encoders: [EncoderSetup; MAX_ENCODERS],
    pub encoder_count: usize,
}

impl Layout {
    pub const fn new() -> Self {
        Self {
            roles: [PinRole::Unused; INPUT_PINS.len()],
            presses: [PressMode::Instant; INPUT_PINS.len()],
            encoders: [EncoderSetup {
                a: 0,
                b: 0,
                steps_per_detent: DEFAULT_STEPS_PER_DETENT,
                reverse: false,
            }; MAX_ENCODERS],
            encoder_count: 0,
        }
    }

    pub fn role(&self, pin: u8) -> PinRole {
        pin_index(pin).map_or(PinRole::Unused, |index| self.roles[index])
    }

    pub fn press_mode(&self, pin: u8) -> PressMode {
        pin_index(pin).map_or(PressMode::Instant, |index| self.presses[index])
    }

    pub fn encoders(&self) -> &[EncoderSetup] {
        &self.encoders[..self.encoder_count]
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self::new()
    }
}

impl PinRole {
    pub fn debounce_ms(self) -> Option<u8> {
        match self {
            PinRole::Unused => Some(DEFAULT_DEBOUNCE_MS),
            PinRole::Button { debounce_ms } | PinRole::Switch { debounce_ms } => Some(debounce_ms),
            PinRole::EncoderA(_) | PinRole::EncoderB(_) => None,
        }
    }

    pub fn trigger(self, pin: u8, edge: Edge) -> Option<Trigger> {
        match (self, edge) {
            (PinRole::Switch { .. }, Edge::Pressed) => Some(Trigger::SwitchOn(pin)),
            (PinRole::Switch { .. }, Edge::Released) => Some(Trigger::SwitchOff(pin)),
            _ => None,
        }
    }
}

pub fn pin_index(pin: u8) -> Option<usize> {
    INPUT_PINS.iter().position(|&candidate| candidate == pin)
}

// Bindings

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Press(u8),
    LongPress(u8),
    SwitchOn(u8),
    SwitchOff(u8),
    Turn(u8, Direction),
}

impl Trigger {
    pub fn for_press(pin: u8, action: PressAction) -> Self {
        match action {
            PressAction::Short | PressAction::Repeat => Trigger::Press(pin),
            PressAction::Long => Trigger::LongPress(pin),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MacroEntry {
    trigger: Trigger,
    start: usize,
    end: usize,
}

pub struct Bindings {
    layout: Layout,
    keyboard_layout: KeyboardLayout,
    entries: [MacroEntry; MAX_MACROS],
    count: usize,
    code: [u8; MACRO_STORAGE_SIZE],
    used: usize,
}

impl Bindings {
    pub const fn new() -> Self {
        Self {
            layout: Layout::new(),
            keyboard_layout: KeyboardLayout::DEFAULT,
            entries: [MacroEntry {
                trigger: Trigger::Press(0),
                start: 0,
                end: 0,
            }; MAX_MACROS],
            count: 0,
            code: [0; MACRO_STORAGE_SIZE],
            used: 0,
        }
    }

    pub fn clear(&mut self) {
        self.layout = Layout::new();
        self.keyboard_layout = KeyboardLayout::DEFAULT;
        self.count = 0;
        self.used = 0;
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn keyboard_layout(&self) -> KeyboardLayout {
        self.keyboard_layout
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn macro_for(&self, trigger: Trigger) -> Option<&[u8]> {
        self.entries[..self.count]
            .iter()
            .find(|entry| entry.trigger == trigger)
            .map(|entry| &self.code[entry.start..entry.end])
    }

    pub fn macro_for_pin(&self, pin: u8) -> Option<&[u8]> {
        self.macro_for(Trigger::Press(pin))
    }

    fn claim_pin(&mut self, pin: u8, role: PinRole) -> Result<(), ConfigError> {
        let index = pin_index(pin).ok_or(ConfigError::UnusablePin(pin))?;
        if self.layout.roles[index] != PinRole::Unused {
            return Err(ConfigError::DuplicatePin(pin));
        }
        self.layout.roles[index] = role;
        Ok(())
    }

    fn set_press_mode(&mut self, pin: u8, tile: &Tile<'_>) {
        let Some(index) = pin_index(pin) else {
            return;
        };
        self.layout.presses[index] = if self.macro_for(Trigger::LongPress(pin)).is_some() {
            PressMode::LongPress {
                after_ms: tile.long_press_ms,
            }
        } else if tile.repeat {
            PressMode::Repeat {
                delay_ms: tile.repeat_delay_ms,
                interval_ms: tile.repeat_interval_ms,
            }
        } else {
            PressMode::Instant
        };
    }

    fn add_encoder(&mut self, setup: EncoderSetup) -> Result<u8, ConfigError> {
        let index = self.layout.encoder_count;
        let number = u8::try_from(index).map_err(|_| ConfigError::InvalidStructure("encoders"))?;
        self.claim_pin(setup.a, PinRole::EncoderA(number))?;
        self.claim_pin(setup.b, PinRole::EncoderB(number))?;
        self.layout.encoders[index] = setup;
        self.layout.encoder_count += 1;
        Ok(number)
    }

    fn compile_macro(
        &mut self,
        value: FunctionValue<'_>,
        error_pin: u8,
    ) -> Result<(usize, usize), ConfigError> {
        let start = self.used;
        let mut writer = MacroWriter::new(&mut self.code[start..]);
        let result = match value {
            FunctionValue::Text(text) => macros::compile_legacy(text, &mut writer),
            FunctionValue::Object(json) => macros::compile_function(json, &mut writer),
        };
        let length = writer.len();
        match result {
            Ok(()) if length > MAX_MACRO_SIZE => Err(ConfigError::MacroTooLarge(error_pin)),
            Ok(()) => Ok((start, start + length)),
            Err(MacroError::TooLarge) => Err(ConfigError::MacrosTooLarge),
            Err(_) => Err(ConfigError::InvalidMacro(error_pin)),
        }
    }

    fn add_macro(
        &mut self,
        trigger: Option<Trigger>,
        value: FunctionValue<'_>,
        error_pin: u8,
    ) -> Result<(), ConfigError> {
        let (start, end) = self.compile_macro(value, error_pin)?;
        let Some(trigger) = trigger else {
            return Ok(());
        };
        if start == end {
            return Ok(());
        }
        let entry = self
            .entries
            .get_mut(self.count)
            .ok_or(ConfigError::MacrosTooLarge)?;
        *entry = MacroEntry {
            trigger,
            start,
            end,
        };
        self.count += 1;
        self.used = end;
        Ok(())
    }
}

impl Default for Bindings {
    fn default() -> Self {
        Self::new()
    }
}
