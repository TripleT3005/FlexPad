use super::{
    Bindings, ConfigError, EncoderSetup, MAX_CONFIG_SIZE, MAX_TILE_ENTRIES, PinRole,
    SUPPORTED_FORMAT, Trigger,
};
use crate::encoder::Direction;
use crate::json::{JsonStr, Parser, remember};
use flexpad_shared::components::limits::{
    DEFAULT_DEBOUNCE_MS, DEFAULT_LONG_PRESS_MS, DEFAULT_REPEAT_DELAY_MS,
    DEFAULT_REPEAT_INTERVAL_MS, DEFAULT_STEPS_PER_DETENT, MAX_DEBOUNCE_MS, MAX_LONG_PRESS_MS,
    MAX_REPEAT_DELAY_MS, MAX_REPEAT_INTERVAL_MS, MIN_LONG_PRESS_MS, MIN_REPEAT_DELAY_MS,
    MIN_REPEAT_INTERVAL_MS, STEPS_PER_DETENT,
};
use flexpad_shared::components::{BUTTON, ENCODER, SWITCH, functions, parameters, pins};
use flexpad_shared::layouts::KeyboardLayout;

// Tiles

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FunctionValue<'a> {
    Text(JsonStr<'a>),
    Object(&'a [u8]),
}

#[derive(Clone, Copy)]
struct Entries<T: Copy, const N: usize> {
    items: [Option<T>; N],
    count: usize,
}

impl<T: Copy, const N: usize> Entries<T, N> {
    const fn new() -> Self {
        Self {
            items: [None; N],
            count: 0,
        }
    }

    fn push(&mut self, item: T) -> Result<(), ConfigError> {
        let slot = self
            .items
            .get_mut(self.count)
            .ok_or(ConfigError::InvalidStructure("tile"))?;
        *slot = Some(item);
        self.count += 1;
        Ok(())
    }

    fn iter(&self) -> impl Iterator<Item = T> + '_ {
        self.items[..self.count].iter().flatten().copied()
    }

    fn has_duplicate<K: PartialEq>(&self, key: impl Fn(T) -> K) -> bool {
        self.iter().enumerate().any(|(index, item)| {
            self.iter()
                .skip(index + 1)
                .any(|other| key(other) == key(item))
        })
    }
}

pub(super) struct Tile<'a> {
    kind: Option<JsonStr<'a>>,
    pins: Entries<(JsonStr<'a>, Option<u8>), MAX_TILE_ENTRIES>,
    functions: Entries<(JsonStr<'a>, FunctionValue<'a>), MAX_TILE_ENTRIES>,
    debounce_ms: u8,
    steps_per_detent: u8,
    reverse: bool,
    pub(super) long_press_ms: u16,
    pub(super) repeat: bool,
    pub(super) repeat_delay_ms: u16,
    pub(super) repeat_interval_ms: u16,
}

impl<'a> Tile<'a> {
    fn new() -> Self {
        Self {
            kind: None,
            pins: Entries::new(),
            functions: Entries::new(),
            debounce_ms: DEFAULT_DEBOUNCE_MS,
            steps_per_detent: DEFAULT_STEPS_PER_DETENT,
            reverse: false,
            long_press_ms: DEFAULT_LONG_PRESS_MS,
            repeat: false,
            repeat_delay_ms: DEFAULT_REPEAT_DELAY_MS,
            repeat_interval_ms: DEFAULT_REPEAT_INTERVAL_MS,
        }
    }

    fn pin(&self, role: &str) -> Option<u8> {
        self.pins
            .iter()
            .find(|(name, _)| name.eq_str(role))
            .and_then(|(_, pin)| pin)
    }

    fn check_names(&self, roles: &[&str], functions: &[&str]) -> Result<(), ConfigError> {
        if self
            .pins
            .iter()
            .any(|(name, _)| !roles.iter().any(|role| name.eq_str(role)))
        {
            return Err(ConfigError::UnknownRole);
        }
        if self
            .functions
            .iter()
            .any(|(name, _)| !functions.iter().any(|function| name.eq_str(function)))
        {
            return Err(ConfigError::UnknownFunction);
        }
        if self.pins.has_duplicate(|(name, _)| name) {
            return Err(ConfigError::DuplicateRole);
        }
        if self.functions.has_duplicate(|(name, _)| name) {
            return Err(ConfigError::DuplicateFunction);
        }
        Ok(())
    }

    fn apply(&self, bindings: &mut Bindings) -> Result<(), ConfigError> {
        match self.kind {
            None => self.apply_legacy(bindings),
            Some(kind) if kind.eq_str(BUTTON.id) => self.apply_button(bindings),
            Some(kind) if kind.eq_str(ENCODER.id) => self.apply_encoder(bindings),
            Some(kind) if kind.eq_str(SWITCH.id) => self.apply_switch(bindings),
            Some(_) => Err(ConfigError::UnknownKind),
        }
    }

    fn apply_legacy(&self, bindings: &mut Bindings) -> Result<(), ConfigError> {
        for (_, value) in self.functions.iter() {
            let FunctionValue::Object(json) = value else {
                continue;
            };
            let (pin, text) = parse_legacy_slot(json)?;
            if let Some(pin) = pin {
                bindings.claim_pin(
                    pin,
                    PinRole::Button {
                        debounce_ms: DEFAULT_DEBOUNCE_MS,
                    },
                )?;
            }
            bindings.add_macro(
                pin.map(Trigger::Press),
                FunctionValue::Text(text),
                pin.unwrap_or(0),
            )?;
        }
        Ok(())
    }

    fn apply_button(&self, bindings: &mut Bindings) -> Result<(), ConfigError> {
        self.check_names(BUTTON.pins, BUTTON.functions)?;
        let pin = self.pin(pins::SWITCH);
        if let Some(pin) = pin {
            bindings.claim_pin(
                pin,
                PinRole::Button {
                    debounce_ms: self.debounce_ms,
                },
            )?;
        }
        for (name, value) in self.functions.iter() {
            bindings.add_macro(press_trigger(name, pin), value, pin.unwrap_or(0))?;
        }
        if let Some(pin) = pin {
            bindings.set_press_mode(pin, self);
        }
        Ok(())
    }

    fn apply_switch(&self, bindings: &mut Bindings) -> Result<(), ConfigError> {
        self.check_names(SWITCH.pins, SWITCH.functions)?;
        let pin = self.pin(pins::SWITCH);
        if let Some(pin) = pin {
            bindings.claim_pin(
                pin,
                PinRole::Switch {
                    debounce_ms: self.debounce_ms,
                },
            )?;
        }
        for (name, value) in self.functions.iter() {
            let trigger = if name.eq_str(functions::ON) {
                pin.map(Trigger::SwitchOn)
            } else {
                pin.map(Trigger::SwitchOff)
            };
            bindings.add_macro(trigger, value, pin.unwrap_or(0))?;
        }
        Ok(())
    }

    fn apply_encoder(&self, bindings: &mut Bindings) -> Result<(), ConfigError> {
        self.check_names(ENCODER.pins, ENCODER.functions)?;
        let encoder = match (self.pin(pins::A), self.pin(pins::B)) {
            (Some(a), Some(b)) => Some(bindings.add_encoder(EncoderSetup {
                a,
                b,
                steps_per_detent: self.steps_per_detent,
                reverse: self.reverse,
            })?),
            _ => None,
        };
        let switch = self.pin(pins::SWITCH);
        if let Some(pin) = switch {
            bindings.claim_pin(
                pin,
                PinRole::Button {
                    debounce_ms: self.debounce_ms,
                },
            )?;
        }
        let error_pin = self.pin(pins::A).or(switch).unwrap_or(0);
        for (name, value) in self.functions.iter() {
            let trigger = if name.eq_str(functions::TURN_RIGHT) {
                encoder.map(|index| Trigger::Turn(index, Direction::Right))
            } else if name.eq_str(functions::TURN_LEFT) {
                encoder.map(|index| Trigger::Turn(index, Direction::Left))
            } else {
                press_trigger(name, switch)
            };
            bindings.add_macro(trigger, value, error_pin)?;
        }
        if let Some(pin) = switch {
            bindings.set_press_mode(pin, self);
        }
        Ok(())
    }
}

fn press_trigger(name: JsonStr<'_>, pin: Option<u8>) -> Option<Trigger> {
    if name.eq_str(functions::LONG_PRESS) {
        pin.map(Trigger::LongPress)
    } else {
        pin.map(Trigger::Press)
    }
}

// Parsing

pub fn parse_config(json: &[u8], bindings: &mut Bindings) -> Result<(), ConfigError> {
    bindings.clear();
    if json.len() > MAX_CONFIG_SIZE {
        return Err(ConfigError::TooLarge);
    }
    let result = parse_root(json, bindings);
    if result.is_err() {
        bindings.clear();
    }
    result
}

fn parse_root(json: &[u8], bindings: &mut Bindings) -> Result<(), ConfigError> {
    let mut parser = Parser::new(json);
    if parser.peek() != Some(b'{') {
        return Err(ConfigError::InvalidStructure("root"));
    }
    let mut error = None;
    parser
        .object(|parser, key| {
            let result = if key.eq_str("format") {
                parse_format(parser)
            } else if key.eq_str("keyboard_layout") {
                parse_keyboard_layout(parser, bindings)
            } else if key.eq_str("tiles") {
                parse_tiles(parser, bindings)
            } else if key.eq_str("pins") {
                parse_legacy_pins(parser, bindings)
            } else {
                parser.skip_value().map_err(ConfigError::from)
            };
            result.map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))?;
    parser.finish()?;
    Ok(())
}

fn parse_format(parser: &mut Parser<'_>) -> Result<(), ConfigError> {
    match parse_small_number(parser)? {
        Some(1..=SUPPORTED_FORMAT) => Ok(()),
        _ => Err(ConfigError::UnsupportedFormat),
    }
}

fn parse_keyboard_layout(
    parser: &mut Parser<'_>,
    bindings: &mut Bindings,
) -> Result<(), ConfigError> {
    if parser.peek() != Some(b'"') {
        return Err(ConfigError::UnknownLayout);
    }
    let name = parser.string()?;
    bindings.keyboard_layout =
        KeyboardLayout::from_name(name.as_str()).ok_or(ConfigError::UnknownLayout)?;
    Ok(())
}

fn parse_tiles(parser: &mut Parser<'_>, bindings: &mut Bindings) -> Result<(), ConfigError> {
    if parser.peek() != Some(b'[') {
        return Err(ConfigError::InvalidStructure("tiles"));
    }
    let mut error = None;
    parser
        .array(|parser| {
            parse_tile(parser, bindings)
                .map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))
}

fn parse_tile(parser: &mut Parser<'_>, bindings: &mut Bindings) -> Result<(), ConfigError> {
    if parser.peek() != Some(b'{') {
        return Err(ConfigError::InvalidStructure("tile"));
    }
    let mut tile = Tile::new();
    let mut error = None;
    parser
        .object(|parser, key| {
            let result = if key.eq_str("kind") {
                parser
                    .string()
                    .map(|kind| tile.kind = Some(kind))
                    .map_err(ConfigError::from)
            } else if key.eq_str("pins") {
                parse_tile_pins(parser, &mut tile)
            } else if key.eq_str("functions") {
                parse_tile_functions(parser, &mut tile)
            } else if key.eq_str("parameters") {
                parse_tile_parameters(parser, &mut tile)
            } else {
                parser.skip_value().map_err(ConfigError::from)
            };
            result.map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))?;
    tile.apply(bindings)
}

fn parse_tile_pins<'a>(parser: &mut Parser<'a>, tile: &mut Tile<'a>) -> Result<(), ConfigError> {
    if parser.peek() != Some(b'{') {
        return Err(ConfigError::InvalidStructure("pins"));
    }
    let mut error = None;
    parser
        .object(|parser, role| {
            parse_pin(parser)
                .and_then(|pin| tile.pins.push((role, pin)))
                .map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))
}

fn parse_tile_functions<'a>(
    parser: &mut Parser<'a>,
    tile: &mut Tile<'a>,
) -> Result<(), ConfigError> {
    if parser.peek() != Some(b'{') {
        return Err(ConfigError::InvalidStructure("functions"));
    }
    let mut error = None;
    parser
        .object(|parser, name| {
            let value = match parser.peek() {
                Some(b'"') => parser.string().map(FunctionValue::Text),
                Some(b'{') => parser.raw_value().map(FunctionValue::Object),
                _ => {
                    return Err(remember(
                        &mut error,
                        ConfigError::InvalidStructure("function"),
                        parser,
                    ));
                }
            };
            let result = value
                .map_err(ConfigError::from)
                .and_then(|value| tile.functions.push((name, value)));
            result.map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))
}

fn parse_legacy_slot(json: &[u8]) -> Result<(Option<u8>, JsonStr<'_>), ConfigError> {
    let mut parser = Parser::new(json);
    let mut pin = None;
    let mut macro_text = None;
    let mut error = None;
    parser
        .object(|parser, key| {
            let result = if key.eq_str("pin") {
                parse_pin(parser).map(|value| pin = value)
            } else if key.eq_str("macro_str") {
                parser
                    .string()
                    .map(|text| macro_text = Some(text))
                    .map_err(ConfigError::from)
            } else {
                parser.skip_value().map_err(ConfigError::from)
            };
            result.map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))?;
    let macro_text = macro_text.ok_or(ConfigError::InvalidStructure("function"))?;
    Ok((pin, macro_text))
}

fn parse_tile_parameters(parser: &mut Parser<'_>, tile: &mut Tile<'_>) -> Result<(), ConfigError> {
    if parser.peek() != Some(b'{') {
        return Err(ConfigError::InvalidStructure("parameters"));
    }
    let mut error = None;
    parser
        .object(|parser, name| {
            let result = if name.eq_str(parameters::DEBOUNCE_MS) {
                match parse_small_number(parser) {
                    Ok(Some(value)) if value <= MAX_DEBOUNCE_MS => {
                        tile.debounce_ms = value;
                        Ok(())
                    }
                    _ => Err(ConfigError::InvalidParameter(parameters::DEBOUNCE_MS)),
                }
            } else if name.eq_str(parameters::STEPS_PER_DETENT) {
                match parse_small_number(parser) {
                    Ok(Some(value)) if STEPS_PER_DETENT.contains(&value) => {
                        tile.steps_per_detent = value;
                        Ok(())
                    }
                    _ => Err(ConfigError::InvalidParameter(parameters::STEPS_PER_DETENT)),
                }
            } else if name.eq_str(parameters::REVERSE) {
                parse_bool(parser)
                    .map(|value| tile.reverse = value)
                    .ok_or(ConfigError::InvalidParameter(parameters::REVERSE))
            } else if name.eq_str(parameters::LONG_PRESS_MS) {
                parse_duration(parser, MIN_LONG_PRESS_MS, MAX_LONG_PRESS_MS)
                    .map(|value| tile.long_press_ms = value)
                    .ok_or(ConfigError::InvalidParameter(parameters::LONG_PRESS_MS))
            } else if name.eq_str(parameters::REPEAT) {
                parse_bool(parser)
                    .map(|value| tile.repeat = value)
                    .ok_or(ConfigError::InvalidParameter(parameters::REPEAT))
            } else if name.eq_str(parameters::REPEAT_DELAY_MS) {
                parse_duration(parser, MIN_REPEAT_DELAY_MS, MAX_REPEAT_DELAY_MS)
                    .map(|value| tile.repeat_delay_ms = value)
                    .ok_or(ConfigError::InvalidParameter(parameters::REPEAT_DELAY_MS))
            } else if name.eq_str(parameters::REPEAT_INTERVAL_MS) {
                parse_duration(parser, MIN_REPEAT_INTERVAL_MS, MAX_REPEAT_INTERVAL_MS)
                    .map(|value| tile.repeat_interval_ms = value)
                    .ok_or(ConfigError::InvalidParameter(
                        parameters::REPEAT_INTERVAL_MS,
                    ))
            } else {
                parser.skip_value().map_err(ConfigError::from)
            };
            result.map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))
}

fn parse_bool(parser: &mut Parser<'_>) -> Option<bool> {
    let value = match parser.peek()? {
        b't' => true,
        b'f' => false,
        _ => return None,
    };
    parser.skip_value().ok().map(|_| value)
}

fn parse_duration(parser: &mut Parser<'_>, min: u16, max: u16) -> Option<u16> {
    if !matches!(parser.peek(), Some(b'0'..=b'9')) {
        return None;
    }
    let digits = parser.number().ok()?;
    let digits = digits.as_bytes();
    if digits.len() > 5 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let value = digits
        .iter()
        .fold(0u32, |value, digit| value * 10 + u32::from(digit - b'0'));
    u16::try_from(value)
        .ok()
        .filter(|value| (min..=max).contains(value))
}

fn parse_small_number(parser: &mut Parser<'_>) -> Result<Option<u8>, ConfigError> {
    if !matches!(parser.peek(), Some(b'-' | b'0'..=b'9')) {
        parser.skip_value()?;
        return Ok(None);
    }
    let digits = parser.number()?;
    Ok(parse_digits(digits.as_bytes()))
}

fn parse_pin(parser: &mut Parser<'_>) -> Result<Option<u8>, ConfigError> {
    match parser.peek() {
        Some(b'"') => {
            let text = parser.string()?;
            if text.is_empty() || text.eq_str("-") {
                return Ok(None);
            }
            parse_digits(text.raw())
                .map(Some)
                .ok_or(ConfigError::InvalidPin)
        }
        Some(b'-' | b'0'..=b'9') => parse_digits(parser.number()?.as_bytes())
            .map(Some)
            .ok_or(ConfigError::InvalidPin),
        Some(b'n') => parser.skip_value().map(|_| None).map_err(ConfigError::from),
        _ => Err(ConfigError::InvalidPin),
    }
}

fn parse_digits(digits: &[u8]) -> Option<u8> {
    if digits.is_empty() || digits.len() > 3 || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let value = digits
        .iter()
        .fold(0u16, |value, digit| value * 10 + u16::from(digit - b'0'));
    u8::try_from(value).ok()
}

fn parse_legacy_pins(parser: &mut Parser<'_>, bindings: &mut Bindings) -> Result<(), ConfigError> {
    if parser.peek() != Some(b'{') {
        return Err(ConfigError::InvalidStructure("pins"));
    }
    let mut error = None;
    parser
        .object(|parser, key| {
            let result = parse_digits(key.raw())
                .ok_or(ConfigError::InvalidPin)
                .and_then(|pin| {
                    let text = parser.string()?;
                    bindings.claim_pin(
                        pin,
                        PinRole::Button {
                            debounce_ms: DEFAULT_DEBOUNCE_MS,
                        },
                    )?;
                    bindings.add_macro(Some(Trigger::Press(pin)), FunctionValue::Text(text), pin)
                });
            result.map_err(|config_error| remember(&mut error, config_error, parser))
        })
        .map_err(|json_error| error.unwrap_or(ConfigError::from(json_error)))
}
