use iced::Task;
use std::path::PathBuf;
use std::time::Instant;

use super::profiles::load_profile_items;
use super::{DeviceTask, FlexPadApp, HIGHLIGHT_DURATION, MacroTest, MacroTestState, Message};
use crate::components;
use crate::config::{device_profile_name, save_profile_to_disk};
use crate::device::{
    Connection, DeviceEvent, FlexPadDeviceInfo, InputEvent, MacroTestResult, PinEdge,
    TurnDirection, check_config_size, connect_to_port, fetch_config_from_device,
    run_macro_on_device, scan_flexpad_devices, set_config_to_device,
};
use crate::flasher::{
    FlashEvent, FlashOutcome, FlashSource, embedded_image, find_download_port, update_firmware,
};
use crate::i18n::{format_text, text as tr};
use crate::macros::Macro;
use crate::profile::{self, Tile};
use crate::texts;
use flexpad_shared::components::pins;

impl FlexPadApp {
    // Device access

    fn start_device_task(&mut self, task: DeviceTask) -> bool {
        if self.is_device_busy() {
            return false;
        }
        self.device_task = Some(task);
        self.status_message = task.status().to_string();
        true
    }

    pub fn is_device_busy(&self) -> bool {
        self.device_task.is_some()
    }

    pub(super) fn handle_scan_devices(&mut self) -> Task<Message> {
        if !self.start_device_task(DeviceTask::Scanning) {
            return Task::none();
        }
        in_background(
            || (scan_flexpad_devices(), find_download_port()),
            |(devices, download_port)| Message::DevicesScanned(devices, download_port),
        )
    }

    pub(super) fn handle_devices_scanned(
        &mut self,
        devices: Vec<FlexPadDeviceInfo>,
        download_port: Option<String>,
    ) {
        self.download_port = download_port;
        self.device_task = None;
        self.available_devices = devices;
        if self.available_devices.is_empty() {
            self.status_message = match &self.download_port {
                Some(port) => format_text(
                    texts::MESSAGE_BOOTLOADER_FOUND,
                    &[("port", port), ("button", &tr(texts::FIRMWARE_INSTALL))],
                ),
                None => tr(texts::MESSAGE_NO_DEVICES),
            };
            self.selected_device = None;
        } else {
            self.status_message = format_text(
                texts::MESSAGE_DEVICES_FOUND,
                &[("count", &self.available_devices.len().to_string())],
            );
            self.selected_device =
                rescanned_selection(self.selected_device.as_ref(), &self.available_devices);
        }
    }

    pub(super) fn handle_update_firmware(&mut self) -> Task<Message> {
        if self.is_device_busy() || embedded_image().is_none() {
            return Task::none();
        }
        let source = match (self.serial_port.clone(), self.download_port.clone()) {
            (Some(port), _) => FlashSource::Device(port),
            (None, Some(port_name)) => FlashSource::DownloadPort(port_name),
            (None, None) => {
                self.status_message = tr(texts::MESSAGE_NOT_CONNECTED);
                return Task::none();
            }
        };
        if !self.start_device_task(DeviceTask::Flashing) {
            return Task::none();
        }
        self.serial_port = None;
        self.connected_device = None;
        self.download_port = None;
        self.flash_stage = None;
        Task::run(flash_events(source), Message::Flash)
    }

    pub(super) fn handle_flash_finished(
        &mut self,
        result: Result<FlashOutcome, String>,
    ) -> Task<Message> {
        self.device_task = None;
        self.flash_stage = None;
        match result {
            Ok(FlashOutcome::Restarted) => {
                let scan = self.handle_scan_devices();
                self.status_message = tr(texts::MESSAGE_FIRMWARE_RESTARTED);
                return scan;
            }
            Ok(FlashOutcome::NeedsManualReset) => {
                self.status_message = format_text(
                    texts::MESSAGE_FIRMWARE_MANUAL_RESET,
                    &[("button", &tr(texts::DEVICE_SCAN))],
                );
            }
            Err(e) => {
                self.status_message = format_text(
                    texts::MESSAGE_FIRMWARE_FAILED,
                    &[("error", &e), ("button", &tr(texts::DEVICE_SCAN))],
                );
            }
        }
        Task::none()
    }

    pub(super) fn handle_connect_device(&mut self) -> Task<Message> {
        let Some(device) = self.selected_device.clone() else {
            return Task::none();
        };
        if !self.start_device_task(DeviceTask::Connecting) {
            return Task::none();
        }
        let port_name = device.port_name.clone();
        in_background(
            move || connect_to_port(&port_name),
            move |result| Message::DeviceConnected(device, result),
        )
    }

    pub(super) fn handle_device_connected(
        &mut self,
        device: FlexPadDeviceInfo,
        result: Result<Connection, String>,
    ) {
        self.device_task = None;
        match result {
            Ok(port) => {
                self.status_message = format_text(
                    texts::MESSAGE_CONNECTED_TO,
                    &[("device", &device.device_id)],
                );
                self.serial_port = Some(port);
                self.connected_device = Some(device);
            }
            Err(e) => {
                self.status_message =
                    format_text(texts::MESSAGE_CONNECTION_FAILED, &[("error", &e)]);
            }
        }
    }

    pub(super) fn handle_load_config(&mut self) -> Task<Message> {
        if self.is_device_busy() {
            return Task::none();
        }
        let Some(port) = self.serial_port.clone() else {
            self.status_message = tr(texts::MESSAGE_NOT_CONNECTED);
            return Task::none();
        };
        if !self.start_device_task(DeviceTask::Loading) {
            return Task::none();
        }
        in_background(
            move || fetch_config_from_device(&port),
            Message::ConfigLoaded,
        )
    }

    pub(super) fn handle_config_loaded(&mut self, result: Result<String, String>) {
        self.device_task = None;
        let json_str = match result {
            Ok(json_str) => json_str,
            Err(e) => {
                self.serial_port = None;
                self.connected_device = None;
                self.status_message = format_text(texts::MESSAGE_LOAD_FAILED, &[("error", &e)]);
                return;
            }
        };
        let loaded = match profile::parse_profile(&json_str) {
            Ok(loaded) => loaded,
            Err(e) => {
                self.status_message =
                    format_text(texts::MESSAGE_CONFIG_UNREADABLE, &[("error", &e)]);
                return;
            }
        };

        let requested_name = if loaded.tiles.is_empty() || loaded.profile_name.is_empty() {
            self.connected_device
                .as_ref()
                .map(|dev| dev.device_id.clone())
                .unwrap_or_else(|| "FlexPad_Config".to_string())
        } else {
            loaded.profile_name.clone()
        };
        let profile_name = device_profile_name(&requested_name, &loaded);
        self.keyboard_layout = loaded.keyboard_layout;
        self.tiles = loaded.tiles;
        self.selected_tile_id = None;
        self.current_profile_name = profile_name;
        self.ui.pending_overwrite = false;
        self.ui.expanded_functions.clear();
        self.ui.raw_macro_input = None;
        self.ui.macro_test = None;

        let saved = save_profile_to_disk(&self.current_profile());
        self.finish_saving_device_profile(saved);
    }

    pub(super) fn finish_saving_device_profile(&mut self, saved: Result<PathBuf, String>) {
        match saved {
            Ok(path) => {
                self.saved_profiles = load_profile_items();
                self.selected_profile =
                    self.saved_profiles.iter().find(|p| p.path == path).cloned();

                self.persist_settings(self.current_profile_name.clone());
                self.status_message = tr(texts::MESSAGE_CONFIG_LOADED);
            }
            Err(e) => {
                // The editor now shows the device configuration, which belongs to no saved
                // profile. Keeping the previous selection would make the next save treat it
                // as a rename and remove that other profile.
                self.selected_profile = None;
                self.status_message =
                    format_text(texts::MESSAGE_PROFILE_SAVE_FAILED, &[("error", &e)]);
            }
        }
    }

    pub(super) fn handle_set_config(&mut self) -> Task<Message> {
        if self.is_device_busy() {
            return Task::none();
        }
        let json_str = match self
            .current_profile()
            .to_json()
            .and_then(|json_str| check_config_size(&json_str).map(|()| json_str))
        {
            Ok(json_str) => json_str,
            Err(e) => {
                self.status_message =
                    format_text(texts::MESSAGE_CONFIG_SAVE_FAILED, &[("error", &e)]);
                return Task::none();
            }
        };
        let Some(port) = self.serial_port.clone() else {
            self.status_message = tr(texts::MESSAGE_NOT_CONNECTED);
            return Task::none();
        };
        if !self.start_device_task(DeviceTask::Saving) {
            return Task::none();
        }
        in_background(
            move || set_config_to_device(&port, &json_str),
            Message::ConfigSet,
        )
    }

    pub(super) fn handle_test_macro(&mut self, function: String) -> Task<Message> {
        let Some(port) = self.serial_port.clone() else {
            self.status_message = tr(texts::MESSAGE_NOT_CONNECTED);
            return Task::none();
        };
        let Some(tile) = self.selected_tile() else {
            return Task::none();
        };
        let tile_id = tile.id.clone();
        let function_json = match serde_json::to_string(&Macro {
            actions: tile.macro_for(&function).to_vec(),
        }) {
            Ok(json) => json,
            Err(e) => {
                self.status_message = format_text(
                    texts::MESSAGE_TEST_PREPARE_FAILED,
                    &[("error", &e.to_string())],
                );
                return Task::none();
            }
        };
        if !self.start_device_task(DeviceTask::TestingMacro) {
            return Task::none();
        }
        self.ui.macro_test = Some(MacroTest {
            tile_id: tile_id.clone(),
            function: function.clone(),
            state: MacroTestState::Sending,
        });
        in_background(
            move || run_macro_on_device(&port, &function_json),
            move |result| Message::MacroTested(tile_id, function, result),
        )
    }

    pub(super) fn handle_macro_tested(
        &mut self,
        tile_id: String,
        function: String,
        result: Result<MacroTestResult, String>,
    ) {
        self.device_task = None;
        let state = match result {
            Ok(result) => MacroTestState::Done(result),
            Err(e) => MacroTestState::Failed(e),
        };
        self.status_message = state.to_string();
        // The pending test is dropped when the tiles are replaced or the tile is deleted,
        // so an answer that arrives afterwards must not land on a tile with the same ID.
        if let Some(test) = &mut self.ui.macro_test
            && test.tile_id == tile_id
            && test.function == function
            && test.state == MacroTestState::Sending
        {
            test.state = state;
        }
    }

    pub(super) fn handle_config_set(&mut self, result: Result<(), String>) {
        self.device_task = None;
        self.status_message = match result {
            Ok(()) => tr(texts::MESSAGE_CONFIG_SAVED),
            Err(e) => format_text(texts::MESSAGE_CONFIG_SAVE_FAILED, &[("error", &e)]),
        };
    }

    // Live wiring

    pub(super) fn handle_device_event(&mut self, event: DeviceEvent, now: Instant) {
        match event {
            DeviceEvent::Disconnected => {
                if self.serial_port.take().is_some() {
                    self.connected_device = None;
                    self.ui.highlighted_tiles.clear();
                    self.status_message = tr(texts::MESSAGE_UNPLUGGED);
                }
            }
            DeviceEvent::Input(input) => self.handle_input_event(input, now),
        }
    }

    fn handle_input_event(&mut self, event: InputEvent, now: Instant) {
        let tile = tile_for_input(&self.tiles, event);
        if let Some(status) = input_status(event, tile) {
            self.status_message = status;
        }
        if let Some(id) = tile.map(|tile| tile.id.clone()) {
            self.ui.highlighted_tiles.retain(|(other, _)| *other != id);
            self.ui
                .highlighted_tiles
                .push((id, now + HIGHLIGHT_DURATION));
        }
    }
}

// Helpers

// The previous selection carries the firmware version of the earlier scan, so it is replaced by
// the same device from the new scan, e.g. after a firmware update.
fn rescanned_selection(
    previous: Option<&FlexPadDeviceInfo>,
    devices: &[FlexPadDeviceInfo],
) -> Option<FlexPadDeviceInfo> {
    previous
        .and_then(|previous| {
            devices
                .iter()
                .find(|device| device.device_id == previous.device_id)
                .or_else(|| {
                    devices
                        .iter()
                        .find(|device| device.port_name == previous.port_name)
                })
        })
        .or_else(|| devices.first())
        .cloned()
}

fn tile_for_input(tiles: &[Tile], event: InputEvent) -> Option<&Tile> {
    match event {
        InputEvent::Pin(pin, _) => tiles
            .iter()
            .find(|tile| tile.pins.values().any(|&used| used == pin)),
        InputEvent::Encoder(pin_a, _) => tiles.iter().find(|tile| tile.pin(pins::A) == Some(pin_a)),
    }
}

fn input_status(event: InputEvent, tile: Option<&Tile>) -> Option<String> {
    let target = tile.map_or_else(
        || tr(texts::MESSAGE_NOT_ASSIGNED),
        |tile| tile.display_name.clone(),
    );
    let is_switch = tile.is_some_and(|tile| tile.kind == components::SWITCH_KIND);
    let (key, pin) = match event {
        InputEvent::Pin(pin, PinEdge::Pressed) if is_switch => (texts::MESSAGE_SWITCH_ON, pin),
        InputEvent::Pin(pin, PinEdge::Released) if is_switch => (texts::MESSAGE_SWITCH_OFF, pin),
        InputEvent::Pin(pin, PinEdge::Pressed) => (texts::MESSAGE_PIN_PRESSED, pin),
        InputEvent::Pin(_, PinEdge::Released) => return None,
        InputEvent::Encoder(pin_a, TurnDirection::Right) => (texts::MESSAGE_ENCODER_RIGHT, pin_a),
        InputEvent::Encoder(pin_a, TurnDirection::Left) => (texts::MESSAGE_ENCODER_LEFT, pin_a),
    };
    Some(format_text(
        key,
        &[("pin", &pin.to_string()), ("target", &target)],
    ))
}

fn flash_events(source: FlashSource) -> impl iced::futures::Stream<Item = FlashEvent> {
    iced::stream::channel(16, async move |mut output| {
        use iced::futures::SinkExt;
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        let worker = tokio::task::spawn_blocking(move || {
            let progress = sender.clone();
            let result = update_firmware(source, &mut |stage| {
                let _ = progress.send(FlashEvent::Progress(stage));
            });
            let _ = sender.send(FlashEvent::Finished(result));
        });
        while let Some(event) = receiver.recv().await {
            let _ = output.send(event).await;
        }
        if let Err(e) = worker.await {
            let _ = output
                .send(FlashEvent::Finished(Err(format_text(
                    texts::ERROR_UPDATE_STOPPED,
                    &[("error", &e.to_string())],
                ))))
                .await;
        }
    })
}

fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) -> Message + Send + 'static,
) -> Task<Message> {
    Task::perform(
        async move { tokio::task::spawn_blocking(work).await },
        move |result| result.map_or(Message::DeviceTaskFailed, done),
    )
}
