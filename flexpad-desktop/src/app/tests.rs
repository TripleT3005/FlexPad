use super::*;
use crate::device::{InputEvent, PinEdge, TurnDirection};
use crate::flasher::FlashOutcome;

fn test_app() -> FlexPadApp {
    FlexPadApp {
        status_message: String::new(),
        theme_mode: iced::theme::Mode::None,
        available_devices: Vec::new(),
        selected_device: Some(device()),
        connected_device: None,
        serial_port: None,
        device_task: None,
        tiles: Vec::new(),
        selected_tile_id: None,
        dragging_tile_id: None,
        selected_component: None,
        current_profile_name: "Test".to_string(),
        keyboard_layout: KeyboardLayout::default(),
        saved_profiles: Vec::new(),
        selected_profile: None,
        check_for_updates: true,
        available_update: None,
        language: None,
        languages: Vec::new(),
        flash_stage: None,
        download_port: None,
        ui: UiState::default(),
    }
}

fn device() -> FlexPadDeviceInfo {
    FlexPadDeviceInfo {
        port_name: "COM9".to_string(),
        device_id: "FlexPad-0123456789AB".to_string(),
        firmware_version: Some("0.2.0".to_string()),
        protocol_version: 1,
    }
}

// Update notice

fn release() -> ReleaseInfo {
    ReleaseInfo {
        version: "0.3.0".to_string(),
        url: concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/tag/v0.3.0").to_string(),
    }
}

#[test]
fn a_found_release_is_kept_and_errors_leave_it() {
    let mut app = test_app();

    let _ = app.update(Message::UpdateChecked(Ok(Some(release()))));
    assert_eq!(app.available_update, Some(release()));

    let _ = app.update(Message::UpdateChecked(Err("offline".to_string())));
    assert_eq!(app.available_update, Some(release()));
}

#[test]
fn switching_the_check_off_clears_the_notice_and_ignores_results() {
    let mut app = test_app();
    app.available_update = Some(release());
    app.check_for_updates = false;

    let _ = app.handle_check_for_update();
    let _ = app.update(Message::UpdateChecked(Ok(Some(release()))));
    assert_eq!(app.available_update, Some(release()));

    app.available_update = None;
    let _ = app.update(Message::UpdateChecked(Ok(Some(release()))));
    assert_eq!(app.available_update, None);
}

// Device access

#[test]
fn a_running_access_blocks_further_accesses() {
    let mut app = test_app();

    let _ = app.update(Message::ScanDevices);
    let _ = app.update(Message::ConnectDevice);
    let _ = app.update(Message::LoadConfig);
    let _ = app.update(Message::SetConfig);

    assert!(app.is_device_busy());
    assert_eq!(app.device_task, Some(DeviceTask::Scanning));
    assert_eq!(app.status_message, DeviceTask::Scanning.status());
}

#[test]
fn success_ends_the_access() {
    let mut app = test_app();
    app.selected_device = None;

    let _ = app.update(Message::ScanDevices);
    let _ = app.update(Message::DevicesScanned(vec![device()], None));

    assert!(!app.is_device_busy());
    assert_eq!(app.available_devices, [device()]);
    assert_eq!(app.selected_device, Some(device()));
    assert_eq!(app.status_message, "Found 1 device(s).");
}

fn device_on(port_name: &str, device_id: &str, firmware: &str) -> FlexPadDeviceInfo {
    FlexPadDeviceInfo {
        port_name: port_name.to_string(),
        device_id: device_id.to_string(),
        firmware_version: Some(firmware.to_string()),
        protocol_version: 1,
    }
}

#[test]
fn a_new_scan_replaces_the_selection_with_its_current_data() {
    let mut app = test_app();
    let other = device_on("COM3", "FlexPad-FFFFFFFFFFFF", "0.3.0");
    let updated = device_on("COM9", "FlexPad-0123456789AB", "0.3.0");

    let _ = app.update(Message::DevicesScanned(
        vec![other.clone(), updated.clone()],
        None,
    ));
    assert_eq!(app.selected_device, Some(updated));

    let moved = device_on("COM12", "FlexPad-0123456789AB", "0.3.0");
    let _ = app.update(Message::DevicesScanned(
        vec![other.clone(), moved.clone()],
        None,
    ));
    assert_eq!(app.selected_device, Some(moved));

    let replaced = device_on("COM12", "FlexPad-AAAAAAAAAAAA", "0.3.0");
    let _ = app.update(Message::DevicesScanned(
        vec![other.clone(), replaced.clone()],
        None,
    ));
    assert_eq!(app.selected_device, Some(replaced));

    let _ = app.update(Message::DevicesScanned(vec![other.clone()], None));
    assert_eq!(app.selected_device, Some(other));
}

#[test]
fn connecting_after_a_firmware_update_uses_the_new_version() {
    let mut app = test_app();
    app.device_task = Some(DeviceTask::Flashing);

    let _ = app.update(Message::Flash(FlashEvent::Finished(Ok(
        FlashOutcome::Restarted,
    ))));
    let updated = device_on("COM9", "FlexPad-0123456789AB", "0.3.0");
    let _ = app.update(Message::DevicesScanned(vec![updated.clone()], None));
    let _ = app.update(Message::ConnectDevice);
    assert_eq!(app.device_task, Some(DeviceTask::Connecting));
    let _ = app.update(Message::DeviceConnected(
        updated.clone(),
        Ok(Connection::open(UnpluggedLink)),
    ));

    assert_eq!(app.selected_device, Some(updated.clone()));
    assert_eq!(app.connected_device, Some(updated));
}

#[test]
fn errors_end_the_access() {
    let mut app = test_app();

    let _ = app.update(Message::ConnectDevice);
    assert_eq!(app.device_task, Some(DeviceTask::Connecting));
    let _ = app.update(Message::DeviceConnected(
        device(),
        Err("Access denied".to_string()),
    ));
    assert!(!app.is_device_busy());
    assert!(app.connected_device.is_none());
    assert_eq!(app.status_message, "Connection failed: Access denied");

    app.device_task = Some(DeviceTask::Saving);
    let _ = app.update(Message::ConfigSet(Err("timeout".to_string())));
    assert!(!app.is_device_busy());
    assert_eq!(app.status_message, "Failed to save config: timeout");

    app.device_task = Some(DeviceTask::Loading);
    let _ = app.update(Message::ConfigLoaded(Err("timeout".to_string())));
    assert!(!app.is_device_busy());
    assert_eq!(app.status_message, "Error: timeout. Disconnected.");

    app.device_task = Some(DeviceTask::Loading);
    let _ = app.update(Message::ConfigLoaded(Ok("[]".to_string())));
    assert!(!app.is_device_busy());
    assert!(
        app.status_message
            .starts_with("Could not read the device configuration")
    );

    app.device_task = Some(DeviceTask::Scanning);
    let _ = app.update(Message::DeviceTaskFailed);
    assert!(!app.is_device_busy());
}

#[test]
fn disconnecting_waits_for_a_running_access() {
    let mut app = test_app();
    app.connected_device = Some(device());
    app.device_task = Some(DeviceTask::Saving);

    let _ = app.update(Message::DisconnectDevice);
    assert!(app.connected_device.is_some());

    app.device_task = None;
    let _ = app.update(Message::DisconnectDevice);
    assert!(app.connected_device.is_none());
}

#[test]
fn a_failed_save_after_loading_drops_the_previous_selection() {
    let mut app = test_app();
    app.selected_profile = Some(ProfileItem {
        name: "Other".to_string(),
        path: PathBuf::from("Other.json"),
    });

    app.finish_saving_device_profile(Err("disk full".to_string()));

    assert_eq!(app.selected_profile, None);
    assert_eq!(app.status_message, "Failed to save profile: disk full");
}

// Firmware update

#[test]
fn scanning_reports_a_board_in_bootloader_mode() {
    let mut app = test_app();

    let _ = app.update(Message::ScanDevices);
    let _ = app.update(Message::DevicesScanned(
        Vec::new(),
        Some("COM10".to_string()),
    ));

    assert_eq!(app.download_port.as_deref(), Some("COM10"));
    assert!(app.status_message.contains("bootloader mode is on COM10"));
}

#[test]
fn firmware_update_tracks_progress_until_finished() {
    let mut app = test_app();
    app.device_task = Some(DeviceTask::Flashing);

    let stage = FlashStage::Writing {
        written: 1024,
        total: 4096,
    };
    let _ = app.update(Message::Flash(FlashEvent::Progress(stage)));
    assert_eq!(app.flash_stage, Some(stage));
    assert!(app.is_device_busy());

    let _ = app.update(Message::Flash(FlashEvent::Finished(Ok(
        FlashOutcome::NeedsManualReset,
    ))));
    assert!(!app.is_device_busy());
    assert_eq!(app.flash_stage, None);
    assert!(app.status_message.contains("Press RESET"));

    app.device_task = Some(DeviceTask::Flashing);
    let _ = app.update(Message::Flash(FlashEvent::Finished(Err(
        "the bootloader did not respond".to_string(),
    ))));
    assert!(!app.is_device_busy());
    assert!(
        app.status_message
            .starts_with("Firmware update failed: the bootloader did not respond")
    );

    app.device_task = Some(DeviceTask::Flashing);
    let _ = app.update(Message::Flash(FlashEvent::Finished(Ok(
        FlashOutcome::Restarted,
    ))));
    assert_eq!(app.device_task, Some(DeviceTask::Scanning));
    assert!(app.status_message.starts_with("Firmware updated."));
}

#[test]
fn firmware_update_needs_a_device_and_an_idle_port() {
    let mut app = test_app();
    app.download_port = Some("COM10".to_string());
    app.device_task = Some(DeviceTask::Saving);

    let _ = app.update(Message::UpdateFirmware);
    assert_eq!(app.device_task, Some(DeviceTask::Saving));
    assert_eq!(app.download_port.as_deref(), Some("COM10"));

    app.device_task = None;
    app.download_port = None;
    let _ = app.update(Message::UpdateFirmware);
    assert!(!app.is_device_busy());
}

// Live wiring

fn wired_app() -> FlexPadApp {
    let mut button = Tile::new(
        components::find("button").unwrap(),
        KeyboardLayout::default(),
        "copy".to_string(),
        "Copy".to_string(),
        0.0,
        0.0,
    );
    button.set_pin("switch", Some(4));
    let mut encoder = Tile::new(
        components::find("ec11").unwrap(),
        KeyboardLayout::default(),
        "volume".to_string(),
        "Volume".to_string(),
        0.0,
        0.0,
    );
    encoder.set_pin("a", Some(15));
    encoder.set_pin("b", Some(16));
    encoder.set_pin("switch", Some(17));
    let mut app = test_app();
    app.tiles = vec![button, encoder];
    app
}

fn input(app: &mut FlexPadApp, event: InputEvent, now: Instant) {
    app.handle_device_event(DeviceEvent::Input(event), now);
}

#[test]
fn pin_events_highlight_their_tile() {
    let mut app = wired_app();
    let now = Instant::now();

    input(&mut app, InputEvent::Pin(4, PinEdge::Pressed), now);
    assert_eq!(app.ui.highlighted_tile_ids(), ["copy"]);
    assert_eq!(app.status_message, "GPIO 4 pressed – Copy");

    input(&mut app, InputEvent::Pin(17, PinEdge::Pressed), now);
    assert_eq!(app.ui.highlighted_tile_ids(), ["copy", "volume"]);
    assert_eq!(app.status_message, "GPIO 17 pressed – Volume");

    input(&mut app, InputEvent::Pin(4, PinEdge::Released), now);
    assert_eq!(app.ui.highlighted_tile_ids(), ["volume", "copy"]);
    assert_eq!(app.status_message, "GPIO 17 pressed – Volume");
}

#[test]
fn switch_events_show_on_and_off() {
    let mut app = wired_app();
    let mut switch = Tile::new(
        components::find("toggle-switch").unwrap(),
        KeyboardLayout::default(),
        "light".to_string(),
        "Light".to_string(),
        0.0,
        0.0,
    );
    switch.set_pin("switch", Some(5));
    app.tiles.push(switch);
    let now = Instant::now();

    input(&mut app, InputEvent::Pin(5, PinEdge::Pressed), now);
    assert_eq!(app.ui.highlighted_tile_ids(), ["light"]);
    assert_eq!(app.status_message, "Switch on GPIO 5 turned on – Light");

    input(&mut app, InputEvent::Pin(5, PinEdge::Released), now);
    assert_eq!(app.ui.highlighted_tile_ids(), ["light"]);
    assert_eq!(app.status_message, "Switch on GPIO 5 turned off – Light");
}

#[test]
fn encoder_events_use_pin_a() {
    let mut app = wired_app();
    let now = Instant::now();

    input(&mut app, InputEvent::Encoder(15, TurnDirection::Right), now);
    assert_eq!(app.ui.highlighted_tile_ids(), ["volume"]);
    assert_eq!(
        app.status_message,
        "Encoder on GPIO 15 turned right – Volume"
    );

    app.ui.highlighted_tiles.clear();
    input(&mut app, InputEvent::Encoder(16, TurnDirection::Left), now);
    assert!(app.ui.highlighted_tiles.is_empty());
    assert_eq!(
        app.status_message,
        "Encoder on GPIO 16 turned left – not assigned"
    );
}

#[test]
fn unassigned_pins_only_show_in_the_status_line() {
    let mut app = wired_app();

    input(
        &mut app,
        InputEvent::Pin(12, PinEdge::Pressed),
        Instant::now(),
    );

    assert!(app.ui.highlighted_tiles.is_empty());
    assert_eq!(app.status_message, "GPIO 12 pressed – not assigned");
}

#[test]
fn highlights_expire() {
    let mut app = wired_app();
    let now = Instant::now();

    input(&mut app, InputEvent::Pin(4, PinEdge::Pressed), now);
    let _ = app.update(Message::HighlightTick(now + HIGHLIGHT_DURATION / 2));
    assert_eq!(app.ui.highlighted_tile_ids(), ["copy"]);

    let _ = app.update(Message::HighlightTick(now + HIGHLIGHT_DURATION));
    assert!(app.ui.highlighted_tiles.is_empty());
}

#[test]
fn unplugging_disconnects_and_clears_highlights() {
    let mut app = wired_app();
    app.serial_port = Some(Connection::open(UnpluggedLink));
    app.connected_device = Some(device());
    input(
        &mut app,
        InputEvent::Pin(4, PinEdge::Pressed),
        Instant::now(),
    );

    let _ = app.update(Message::DeviceEvent(DeviceEvent::Disconnected));

    assert!(app.serial_port.is_none());
    assert!(app.connected_device.is_none());
    assert!(app.ui.highlighted_tiles.is_empty());
    assert_eq!(app.status_message, "Device was unplugged! Disconnected.");
}

// Macro test

fn app_ready_to_test() -> FlexPadApp {
    let mut app = wired_app();
    app.serial_port = Some(Connection::open(UnpluggedLink));
    app.connected_device = Some(device());
    app.selected_tile_id = Some("copy".to_string());
    app.tiles[0].functions.insert(
        "press".to_string(),
        Macro {
            actions: vec![MacroAction::Media("mute".to_string())],
        },
    );
    app
}

#[test]
fn testing_needs_a_connection() {
    let mut app = app_ready_to_test();
    app.serial_port = None;

    let _ = app.update(Message::TestMacro("press".to_string()));

    assert!(!app.is_device_busy());
    assert!(app.ui.macro_test.is_none());
    assert_eq!(app.status_message, "Not connected to any device.");
}

#[test]
fn test_results_are_shown_at_their_function() {
    let mut app = app_ready_to_test();

    let _ = app.update(Message::TestMacro("press".to_string()));
    assert_eq!(app.device_task, Some(DeviceTask::TestingMacro));
    assert_eq!(
        app.ui.macro_test_for("copy", "press"),
        Some(&MacroTestState::Sending)
    );

    let _ = app.update(Message::LoadConfig);
    assert_eq!(app.device_task, Some(DeviceTask::TestingMacro));

    let _ = app.update(Message::MacroTested(
        "copy".to_string(),
        "press".to_string(),
        Ok(MacroTestResult::Rejected("unknown_key:hyper".to_string())),
    ));
    assert!(!app.is_device_busy());
    assert_eq!(
        app.ui
            .macro_test_for("copy", "press")
            .map(ToString::to_string)
            .as_deref(),
        Some("Rejected by the device: unknown_key:hyper")
    );
    assert_eq!(app.ui.macro_test_for("volume", "press"), None);
    assert_eq!(app.ui.macro_test_for("copy", "turn_left"), None);
}

#[test]
fn test_states_have_readable_labels() {
    assert_eq!(
        MacroTestState::Done(MacroTestResult::Queued).to_string(),
        "Macro queued on the device."
    );
    assert_eq!(
        MacroTestState::Done(MacroTestResult::Busy).to_string(),
        "The device is busy (macro queue full). Try again."
    );
    assert_eq!(
        MacroTestState::Failed("The device did not answer in time".to_string()).to_string(),
        "Test failed: The device did not answer in time"
    );
}

#[test]
fn editing_the_macro_clears_its_test_result() {
    let mut app = app_ready_to_test();
    app.ui.macro_test = Some(MacroTest {
        tile_id: "copy".to_string(),
        function: "press".to_string(),
        state: MacroTestState::Done(MacroTestResult::Queued),
    });

    let _ = app.update(Message::AddMacroAction(
        "press".to_string(),
        MacroAction::Delay(10),
    ));

    assert!(app.ui.macro_test.is_none());
}

#[test]
fn testing_does_not_change_the_profile() {
    let mut app = app_ready_to_test();
    let before = app.current_profile().to_json().unwrap();

    let _ = app.update(Message::TestMacro("press".to_string()));
    let _ = app.update(Message::MacroTested(
        "copy".to_string(),
        "press".to_string(),
        Ok(MacroTestResult::Queued),
    ));

    assert_eq!(app.current_profile().to_json().unwrap(), before);
    assert_eq!(app.status_message, "Macro queued on the device.");
}

#[test]
fn deleting_the_tile_clears_its_test_result() {
    let mut app = app_ready_to_test();
    app.ui.macro_test = Some(MacroTest {
        tile_id: "copy".to_string(),
        function: "press".to_string(),
        state: MacroTestState::Done(MacroTestResult::Queued),
    });

    let _ = app.update(Message::DeleteSelectedTile);

    assert_eq!(app.ui.macro_test_for("copy", "press"), None);
}

#[test]
fn a_late_answer_for_a_deleted_tile_is_ignored() {
    let mut app = app_ready_to_test();

    let _ = app.update(Message::TestMacro("press".to_string()));
    let _ = app.update(Message::DeleteSelectedTile);
    let _ = app.update(Message::MacroTested(
        "copy".to_string(),
        "press".to_string(),
        Ok(MacroTestResult::Queued),
    ));

    assert!(!app.is_device_busy());
    assert!(app.ui.macro_test.is_none());
    assert_eq!(app.status_message, "Macro queued on the device.");
}

#[test]
fn disconnecting_clears_the_test_result() {
    let mut app = app_ready_to_test();
    app.ui.macro_test = Some(MacroTest {
        tile_id: "copy".to_string(),
        function: "press".to_string(),
        state: MacroTestState::Done(MacroTestResult::Queued),
    });

    let _ = app.update(Message::DisconnectDevice);

    assert!(app.ui.macro_test.is_none());
}

struct UnpluggedLink;

impl std::io::Read for UnpluggedLink {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Ok(0)
    }
}

impl std::io::Write for UnpluggedLink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl crate::device::Link for UnpluggedLink {
    fn is_open(&self) -> bool {
        false
    }
}

#[test]
fn added_tiles_get_unique_ids() {
    let mut app = test_app();
    for _ in 0..3 {
        app.handle_add_tile();
    }
    let ids: Vec<&str> = app.tiles.iter().map(|tile| tile.id.as_str()).collect();
    assert_eq!(ids, ["tile_1", "tile_2", "tile_3"]);
    assert_eq!(app.selected_tile_id.as_deref(), Some("tile_3"));

    app.tiles.remove(0);
    app.handle_add_tile();
    assert_eq!(
        app.tiles.last().map(|tile| tile.id.as_str()),
        Some("tile_4")
    );
    app.handle_add_tile();
    assert_eq!(
        app.tiles.last().map(|tile| tile.id.as_str()),
        Some("tile_5")
    );
}

#[test]
fn presets_press_the_letters_of_the_profile_layout() {
    let mut app = wired_app();
    app.keyboard_layout = KeyboardLayout::from_name("fr").unwrap();
    app.selected_tile_id = Some("copy".to_string());

    let _ = app.update(Message::ApplyPreset(
        "press".to_string(),
        Preset::Chord(&["ControlLeft", "KeyA"]),
    ));

    assert_eq!(
        app.tiles[0].macro_for("press")[..2],
        [
            MacroAction::Press("ControlLeft".to_string()),
            MacroAction::Press("KeyQ".to_string()),
        ]
    );
}
