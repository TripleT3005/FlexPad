// Version

pub const PROTOCOL_VERSION: u32 = 1;

// Device

pub const PRODUCT_NAME: &str = "FlexPad";
// FlexPad uses Espressif's USB vendor ID; the serial number prefix tells it apart from other
// ESP32 boards.
pub const ESPRESSIF_USB_VENDOR_ID: u16 = 0x303A;
pub const SERIAL_NUMBER_PREFIX: &str = "FlexPad-";

// Commands

pub const GET_DEVICE_INFO: &str = "GET_DEVICE_INFO";
pub const GET_CONFIG: &str = "GET_CONFIG";
pub const REBOOT_BOOTLOADER: &str = "REBOOT_BOOTLOADER";
pub const SET_CONFIG_PREFIX: &str = "SET_CONFIG:";
pub const RUN_MACRO_PREFIX: &str = "RUN_MACRO:";

// Responses

pub const DEVICE_INFO_PREFIX: &str = "DEVICE_INFO:";
pub const CONFIG_DATA_PREFIX: &str = "CONFIG_DATA:";
pub const CONFIG_SAVED: &str = "CONFIG_SAVED";
pub const CONFIG_ERROR_PREFIX: &str = "CONFIG_ERROR:";
pub const MACRO_QUEUED: &str = "MACRO_QUEUED";
pub const MACRO_ERROR_PREFIX: &str = "MACRO_ERROR:";
pub const MACRO_BUSY: &str = "MACRO_ERROR:busy";
pub const REBOOTING_PREFIX: &str = "REBOOTING:";
pub const ERROR_PREFIX: &str = "ERROR:";

// Events

pub const EVENT_PREFIX: &str = "EVENT:";
pub const PIN_EVENT: &str = "PIN";
pub const ENCODER_EVENT: &str = "ENCODER";
pub const PRESSED: &str = "PRESSED";
pub const RELEASED: &str = "RELEASED";
pub const RIGHT: &str = "RIGHT";
pub const LEFT: &str = "LEFT";

// Limits

pub const MAX_CONFIG_SIZE: usize = 16 * 1024;
// A full configuration plus room for the command or response prefix and a line ending.
pub const MAX_LINE_LENGTH: usize = MAX_CONFIG_SIZE + 64;
pub const MAX_DELAY_MS: u32 = 60_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_numbers_start_with_the_product_name() {
        assert_eq!(SERIAL_NUMBER_PREFIX, format!("{PRODUCT_NAME}-"));
    }

    #[test]
    fn lines_fit_a_full_configuration() {
        let prefix = SET_CONFIG_PREFIX.len().max(CONFIG_DATA_PREFIX.len());

        assert!(MAX_LINE_LENGTH >= prefix + MAX_CONFIG_SIZE + "\r\n".len());
    }

    #[test]
    fn busy_is_a_macro_error() {
        assert_eq!(MACRO_BUSY, format!("{MACRO_ERROR_PREFIX}busy"));
    }
}
