use core::fmt::{self, Write};

use crate::buttons::Edge;
use crate::config::{ConfigError, MAX_CONFIG_SIZE};
use crate::encoder::Direction;
use crate::macros::{MacroBuffer, MacroError};
use flexpad_shared::protocol::{
    CONFIG_ERROR_PREFIX, CONFIG_SAVED, DEVICE_INFO_PREFIX, ENCODER_EVENT, ERROR_PREFIX,
    EVENT_PREFIX, GET_CONFIG, GET_DEVICE_INFO, MACRO_BUSY, MACRO_ERROR_PREFIX, MACRO_QUEUED,
    PIN_EVENT, PROTOCOL_VERSION, REBOOT_BOOTLOADER, REBOOTING_PREFIX, RUN_MACRO_PREFIX,
    SERIAL_NUMBER_PREFIX, SET_CONFIG_PREFIX,
};

// Constants

pub use flexpad_shared::protocol::PRODUCT_NAME;
pub const MAX_LINE_LENGTH: usize = MAX_CONFIG_SIZE + 64;
pub const EMPTY_CONFIG: &str = "{}";

// Line reading

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineTooLong;

pub struct LineReader<const N: usize> {
    buffer: [u8; N],
    length: usize,
    overflowed: bool,
}

impl<const N: usize> LineReader<N> {
    pub const fn new() -> Self {
        Self {
            buffer: [0; N],
            length: 0,
            overflowed: false,
        }
    }

    pub fn push(&mut self, byte: u8) -> Option<Result<&[u8], LineTooLong>> {
        match byte {
            b'\n' => {
                let length = self.length;
                let overflowed = self.overflowed;
                self.length = 0;
                self.overflowed = false;
                if overflowed {
                    Some(Err(LineTooLong))
                } else {
                    Some(Ok(&self.buffer[..length]))
                }
            }
            b'\r' => None,
            _ if self.overflowed => None,
            _ if self.length == N => {
                self.overflowed = true;
                None
            }
            _ => {
                self.buffer[self.length] = byte;
                self.length += 1;
                None
            }
        }
    }
}

impl<const N: usize> Default for LineReader<N> {
    fn default() -> Self {
        Self::new()
    }
}

// Commands

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command<'a> {
    GetDeviceInfo,
    GetConfig,
    SetConfig(&'a [u8]),
    RunMacro(&'a [u8]),
    RebootBootloader,
    Unknown,
}

pub fn parse_command(line: &[u8]) -> Command<'_> {
    let line = line.trim_ascii();
    if line == GET_DEVICE_INFO.as_bytes() {
        Command::GetDeviceInfo
    } else if line == GET_CONFIG.as_bytes() {
        Command::GetConfig
    } else if line == REBOOT_BOOTLOADER.as_bytes() {
        Command::RebootBootloader
    } else if let Some(payload) = line.strip_prefix(SET_CONFIG_PREFIX.as_bytes()) {
        Command::SetConfig(payload)
    } else if let Some(payload) = line.strip_prefix(RUN_MACRO_PREFIX.as_bytes()) {
        Command::RunMacro(payload)
    } else {
        Command::Unknown
    }
}

pub fn compile_macro(payload: &[u8]) -> Result<MacroBuffer, MacroError<'_>> {
    MacroBuffer::compile(payload)
}

// Responses

pub struct DeviceInfo<'a> {
    pub serial_number: &'a str,
    pub firmware_version: &'a str,
}

pub fn write_response(
    command: Command<'_>,
    info: &DeviceInfo<'_>,
    out: &mut impl Write,
) -> fmt::Result {
    match command {
        Command::GetDeviceInfo => writeln!(
            out,
            "{DEVICE_INFO_PREFIX}{PRODUCT_NAME},{},{},{PROTOCOL_VERSION}",
            info.serial_number, info.firmware_version
        ),
        Command::GetConfig | Command::SetConfig(_) => Ok(()),
        Command::RunMacro(payload) => match compile_macro(payload) {
            Ok(_) => writeln!(out, "{MACRO_QUEUED}"),
            Err(error) => writeln!(out, "{MACRO_ERROR_PREFIX}{error}"),
        },
        Command::RebootBootloader => writeln!(out, "{REBOOTING_PREFIX}bootloader"),
        Command::Unknown => writeln!(out, "{ERROR_PREFIX}unknown_command"),
    }
}

pub fn write_config_saved(out: &mut impl Write) -> fmt::Result {
    writeln!(out, "{CONFIG_SAVED}")
}

pub fn write_config_error(error: ConfigError, out: &mut impl Write) -> fmt::Result {
    writeln!(out, "{CONFIG_ERROR_PREFIX}{error}")
}

pub fn write_storage_error(out: &mut impl Write) -> fmt::Result {
    writeln!(out, "{CONFIG_ERROR_PREFIX}storage")
}

pub fn write_pin_event(pin: u8, edge: Edge, out: &mut impl Write) -> fmt::Result {
    writeln!(out, "{EVENT_PREFIX}{PIN_EVENT}:{pin}:{}", edge.as_str())
}

pub fn write_encoder_event(pin_a: u8, direction: Direction, out: &mut impl Write) -> fmt::Result {
    writeln!(
        out,
        "{EVENT_PREFIX}{ENCODER_EVENT}:{pin_a}:{}",
        direction.as_str()
    )
}

pub fn write_line_too_long(out: &mut impl Write) -> fmt::Result {
    writeln!(out, "{ERROR_PREFIX}line_too_long")
}

pub fn write_macro_busy(out: &mut impl Write) -> fmt::Result {
    writeln!(out, "{MACRO_BUSY}")
}

pub fn write_serial_number(mac: &[u8; 6], out: &mut impl Write) -> fmt::Result {
    out.write_str(SERIAL_NUMBER_PREFIX)?;
    for byte in mac {
        write!(out, "{byte:02X}")?;
    }
    Ok(())
}

// Text buffer

pub struct TextBuffer<const N: usize> {
    buffer: [u8; N],
    length: usize,
}

impl<const N: usize> TextBuffer<N> {
    pub const fn new() -> Self {
        Self {
            buffer: [0; N],
            length: 0,
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buffer[..self.length]
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(self.as_bytes()).unwrap_or_default()
    }

    pub fn clear(&mut self) {
        self.length = 0;
    }
}

impl<const N: usize> Default for TextBuffer<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Write for TextBuffer<N> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let bytes = text.as_bytes();
        let end = self.length + bytes.len();
        if end > N {
            return Err(fmt::Error);
        }
        self.buffer[self.length..end].copy_from_slice(bytes);
        self.length = end;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Line reading

    fn feed<const N: usize>(
        reader: &mut LineReader<N>,
        data: &[u8],
    ) -> Vec<Result<Vec<u8>, LineTooLong>> {
        data.iter()
            .filter_map(|&byte| reader.push(byte).map(|result| result.map(<[u8]>::to_vec)))
            .collect()
    }

    #[test]
    fn line_reader_splits_lines_and_drops_carriage_returns() {
        let mut reader = LineReader::<32>::new();

        let lines = feed(&mut reader, b"GET_CONFIG\r\nGET_DEVICE_INFO\n");

        assert_eq!(
            lines,
            vec![Ok(b"GET_CONFIG".to_vec()), Ok(b"GET_DEVICE_INFO".to_vec())]
        );
    }

    #[test]
    fn line_reader_keeps_partial_line_until_newline() {
        let mut reader = LineReader::<32>::new();

        assert!(feed(&mut reader, b"GET_").is_empty());
        assert_eq!(
            feed(&mut reader, b"CONFIG\n"),
            vec![Ok(b"GET_CONFIG".to_vec())]
        );
    }

    #[test]
    fn line_reader_reports_overflow_once_and_recovers() {
        let mut reader = LineReader::<4>::new();

        let lines = feed(&mut reader, b"TOO_LONG\nOK\n");

        assert_eq!(lines, vec![Err(LineTooLong), Ok(b"OK".to_vec())]);
    }

    // Commands

    #[test]
    fn parse_command_recognizes_known_commands() {
        assert_eq!(parse_command(b"GET_DEVICE_INFO"), Command::GetDeviceInfo);
        assert_eq!(parse_command(b"  GET_CONFIG "), Command::GetConfig);
        assert_eq!(
            parse_command(b"SET_CONFIG:{\"a\":1}"),
            Command::SetConfig(b"{\"a\":1}")
        );
        assert_eq!(
            parse_command(b"REBOOT_BOOTLOADER"),
            Command::RebootBootloader
        );
        assert_eq!(
            parse_command(b"RUN_MACRO:{\"actions\":[]}"),
            Command::RunMacro(b"{\"actions\":[]}")
        );
        assert_eq!(parse_command(b"get_config"), Command::Unknown);
        assert_eq!(parse_command(b""), Command::Unknown);
    }

    // Responses

    fn response(command: Command<'_>) -> String {
        let info = DeviceInfo {
            serial_number: "FlexPad-0123456789AB",
            firmware_version: "0.1.0",
        };
        let mut out = String::new();
        write_response(command, &info, &mut out).unwrap();
        out
    }

    #[test]
    fn device_info_matches_desktop_app_format() {
        let line = response(Command::GetDeviceInfo);

        assert_eq!(line, "DEVICE_INFO:FlexPad,FlexPad-0123456789AB,0.1.0,1\n");
        assert!(line.contains("DEVICE_INFO:FlexPad"));
        assert_eq!(
            line.trim_end().split(',').nth(1),
            Some("FlexPad-0123456789AB")
        );
    }

    #[test]
    fn other_commands_have_fixed_responses() {
        assert_eq!(response(Command::GetConfig), "");
        assert_eq!(response(Command::SetConfig(b"{}")), "");
        assert_eq!(
            response(Command::RebootBootloader),
            "REBOOTING:bootloader\n"
        );
        assert_eq!(response(Command::Unknown), "ERROR:unknown_command\n");
    }

    #[test]
    fn pin_events_have_protocol_text() {
        let mut out = String::new();
        write_pin_event(4, Edge::Pressed, &mut out).unwrap();
        write_pin_event(48, Edge::Released, &mut out).unwrap();

        assert_eq!(out, "EVENT:PIN:4:PRESSED\nEVENT:PIN:48:RELEASED\n");
    }

    #[test]
    fn encoder_events_have_protocol_text() {
        let mut out = String::new();
        write_encoder_event(15, Direction::Right, &mut out).unwrap();
        write_encoder_event(15, Direction::Left, &mut out).unwrap();

        assert_eq!(out, "EVENT:ENCODER:15:RIGHT\nEVENT:ENCODER:15:LEFT\n");
    }

    #[test]
    fn config_results_have_protocol_text() {
        let mut out = String::new();
        write_config_saved(&mut out).unwrap();
        write_config_error(ConfigError::DuplicatePin(4), &mut out).unwrap();
        write_storage_error(&mut out).unwrap();

        assert_eq!(
            out,
            "CONFIG_SAVED\nCONFIG_ERROR:duplicate_pin:4\nCONFIG_ERROR:storage\n"
        );
    }

    #[test]
    fn run_macro_validates_before_queueing() {
        assert_eq!(
            response(Command::RunMacro(
                br#"{"actions":[{"press":"ControlLeft"},{"press":"KeyC"},{"delay":50},{"release":"KeyC"},{"release":"ControlLeft"}]}"#
            )),
            "MACRO_QUEUED\n"
        );
        assert_eq!(
            response(Command::RunMacro(
                br#"{"actions":[{"press":"ControlLeft"},{"press":"hyper"}]}"#
            )),
            "MACRO_ERROR:unknown_key:hyper\n"
        );
        assert_eq!(
            response(Command::RunMacro(br#"{"actions":[{"text":"hi, there"}]}"#)),
            "MACRO_QUEUED\n"
        );
        assert_eq!(
            response(Command::RunMacro(b"P:a,R:a")),
            "MACRO_ERROR:invalid_structure:function\n"
        );
        assert_eq!(
            response(Command::RunMacro(b"{\"actions\":[{\"press\":\"\xFF\"}]}")),
            "MACRO_ERROR:invalid_json:22\n"
        );
    }

    #[test]
    fn long_macro_errors_fit_into_the_response_buffer() {
        let payload = format!(r#"{{"actions":[{{"press":"{}"}}]}}"#, "x".repeat(300));
        let info = DeviceInfo {
            serial_number: "FlexPad-0123456789AB",
            firmware_version: "0.1.0",
        };
        let mut out = TextBuffer::<256>::new();

        write_response(Command::RunMacro(payload.as_bytes()), &info, &mut out).unwrap();

        assert_eq!(
            out.as_str(),
            format!("MACRO_ERROR:unknown_key:{}\n", "x".repeat(64))
        );
    }

    #[test]
    fn serial_number_uses_uppercase_mac() {
        let mut out = String::new();

        write_serial_number(&[0x01, 0x23, 0x45, 0x67, 0x89, 0xAB], &mut out).unwrap();

        assert_eq!(out, "FlexPad-0123456789AB");
    }

    // Text buffer

    #[test]
    fn text_buffer_rejects_text_that_does_not_fit() {
        let mut buffer = TextBuffer::<8>::new();

        assert!(buffer.write_str("FlexPad").is_ok());
        assert!(buffer.write_str("-1").is_err());
        assert_eq!(buffer.as_str(), "FlexPad");
    }
}
