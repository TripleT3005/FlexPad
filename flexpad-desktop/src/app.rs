use iced::widget::{column, container};
use iced::{Element, Length, Subscription, Task};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::canvas;
use crate::components::{self, Component};
use crate::config::{
    app_dirs, load_user_settings, migrate_legacy_files, profile_path, profiles_dir,
    read_profile_file,
};
use crate::constants::PRESETS;
use crate::device::{Connection, DeviceEvent, FlexPadDeviceInfo, MacroTestResult, device_events};
use crate::file_dialog::DialogResult;
use crate::flasher::{FlashEvent, FlashStage};
use crate::i18n::{self, Language, format_text, text as tr};
use crate::keys::KeyboardLayout;
use crate::macros::{Macro, MacroAction, Preset};
use crate::profile::{Profile, Tile};
use crate::system_open;
use crate::texts;
use crate::theme;
use crate::ui::header::{view_header, view_status_bar};
use crate::ui::workspace::view_workspace;
use crate::update::{self, ReleaseInfo};
use crate::window_state::{self, WindowGeometry};

mod device;
mod profiles;
mod settings;

use profiles::{load_profile_items, profile_load_failed};
use settings::check_for_update;

// UI state

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileItem {
    pub name: String,
    pub path: PathBuf,
}

impl std::fmt::Display for ProfileItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

pub struct UiState {
    pub selected_macro_key: String,
    pub macro_delay_input: String,
    pub selected_media_action: String,
    pub macro_text_input: String,
    pub selected_preset: String,
    pub advanced_mode: bool,
    pub expanded_functions: Vec<String>,
    pub raw_macro_input: Option<(String, String)>,
    pub pending_overwrite: bool,
    pub file_dialog_open: bool,
    pub highlighted_tiles: Vec<(String, Instant)>,
    pub macro_test: Option<MacroTest>,
}

impl UiState {
    pub fn highlighted_tile_ids(&self) -> Vec<String> {
        self.highlighted_tiles
            .iter()
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub fn macro_test_for(&self, tile_id: &str, function: &str) -> Option<&MacroTestState> {
        self.macro_test
            .as_ref()
            .filter(|test| test.tile_id == tile_id && test.function == function)
            .map(|test| &test.state)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroTest {
    pub tile_id: String,
    pub function: String,
    pub state: MacroTestState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacroTestState {
    Sending,
    Done(MacroTestResult),
    Failed(String),
}

impl std::fmt::Display for MacroTestState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MacroTestState::Sending => f.write_str(&tr(texts::TEST_SENDING)),
            MacroTestState::Done(MacroTestResult::Queued) => f.write_str(&tr(texts::TEST_QUEUED)),
            MacroTestState::Done(MacroTestResult::Busy) => f.write_str(&tr(texts::TEST_BUSY)),
            MacroTestState::Done(MacroTestResult::Rejected(reason)) => {
                f.write_str(&format_text(texts::TEST_REJECTED, &[("reason", reason)]))
            }
            MacroTestState::Failed(error) => {
                f.write_str(&format_text(texts::TEST_FAILED, &[("error", error)]))
            }
        }
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            selected_macro_key: "ControlLeft".to_string(),
            macro_delay_input: "50".to_string(),
            selected_media_action: "vol_up".to_string(),
            macro_text_input: "".to_string(),
            selected_preset: PRESETS.first().map(|p| p.0.to_string()).unwrap_or_default(),
            advanced_mode: false,
            expanded_functions: Vec::new(),
            raw_macro_input: None,
            pending_overwrite: false,
            file_dialog_open: false,
            highlighted_tiles: Vec::new(),
            macro_test: None,
        }
    }
}

// Constants

const HIGHLIGHT_DURATION: Duration = Duration::from_millis(400);
const HIGHLIGHT_TICK: Duration = Duration::from_millis(100);

// Device tasks

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceTask {
    Scanning,
    Connecting,
    Loading,
    Saving,
    Flashing,
    TestingMacro,
}

impl DeviceTask {
    fn status(self) -> String {
        tr(match self {
            DeviceTask::Scanning => texts::TASK_SCANNING,
            DeviceTask::Connecting => texts::TASK_CONNECTING,
            DeviceTask::Loading => texts::TASK_LOADING,
            DeviceTask::Saving => texts::TASK_SAVING,
            DeviceTask::Flashing => texts::TASK_FLASHING,
            DeviceTask::TestingMacro => texts::TASK_TESTING_MACRO,
        })
    }
}

// App

pub struct FlexPadApp {
    pub status_message: String,
    pub theme_mode: iced::theme::Mode,
    pub available_devices: Vec<FlexPadDeviceInfo>,
    pub selected_device: Option<FlexPadDeviceInfo>,
    pub connected_device: Option<FlexPadDeviceInfo>,
    pub serial_port: Option<Connection>,
    pub device_task: Option<DeviceTask>,

    pub tiles: Vec<Tile>,
    pub selected_tile_id: Option<String>,
    pub dragging_tile_id: Option<String>,
    pub selected_component: Option<&'static Component>,

    pub current_profile_name: String,
    pub keyboard_layout: KeyboardLayout,
    pub saved_profiles: Vec<ProfileItem>,
    pub selected_profile: Option<ProfileItem>,

    pub check_for_updates: bool,
    pub available_update: Option<ReleaseInfo>,

    pub language: Option<String>,
    pub languages: Vec<Language>,

    pub flash_stage: Option<FlashStage>,
    pub download_port: Option<String>,

    pub ui: UiState,
}

// Messages

#[derive(Debug, Clone)]
pub enum Message {
    ScanDevices,
    DeviceSelected(FlexPadDeviceInfo),
    ConnectDevice,
    DisconnectDevice,
    LoadConfig,
    SetConfig,
    DevicesScanned(Vec<FlexPadDeviceInfo>, Option<String>),
    DeviceConnected(FlexPadDeviceInfo, Result<Connection, String>),
    ConfigLoaded(Result<String, String>),
    ConfigSet(Result<(), String>),
    DeviceTaskFailed,
    UpdateFirmware,
    Flash(FlashEvent),
    DeviceEvent(DeviceEvent),
    HighlightTick(Instant),
    CheckForUpdate,
    UpdateChecked(Result<Option<ReleaseInfo>, String>),
    UpdateCheckToggled(bool),
    LanguageSelected(Option<String>),
    CloseRequested(iced::window::Id),
    ThemeModeChanged(iced::theme::Mode),
    WindowRead(iced::window::Id, Option<WindowGeometry>),
    OpenReleasePage,
    ProfileSelected(ProfileItem),
    SaveCurrentProfile,
    NewProfile,
    ProfileNameChanged(String),
    ImportProfile,
    ExportProfile,
    OpenProfilesFolder,
    ImportFileChosen(DialogResult),
    ExportFileChosen(DialogResult),
    CanvasEvent(canvas::CanvasMessage),
    ComponentSelected(&'static Component),
    KeyboardLayoutSelected(KeyboardLayout),
    AddTile,
    SelectTile(String),
    UpdateTileName(String),
    UpdateTilePin(String, Option<u8>),
    UpdateParameter(String, serde_json::Value),
    ToggleFunctionSection(String),
    DeleteSelectedTile,
    MacroKeySelected(String),
    MacroDelayChanged(String),
    MediaActionSelected(String),
    MacroTextChanged(String),
    PresetSelected(String),
    AdvancedModeToggled(bool),
    RawMacroChanged(String, String),
    AddMacroAction(String, MacroAction),
    RemoveMacroAction(String, usize),
    MoveMacroActionUp(String, usize),
    MoveMacroActionDown(String, usize),
    ApplyPreset(String, Preset),
    TestMacro(String),
    MacroTested(String, String, Result<MacroTestResult, String>),
}

impl FlexPadApp {
    // Setup

    pub fn new() -> (Self, Task<Message>) {
        let moved_files = migrate_legacy_files();
        let profiles = load_profile_items();

        let user_settings = load_user_settings();
        i18n::select(user_settings.language.as_deref());
        let mut initial_profile = Profile::default();
        let mut initial_selected = None;
        let mut status_message = if moved_files > 0 {
            format_text(
                texts::MESSAGE_MOVED_FILES,
                &[
                    ("count", &moved_files.to_string()),
                    ("folder", &app_dirs().data.display().to_string()),
                ],
            )
        } else {
            ready_message()
        };

        let target_profile = user_settings
            .last_profile
            .and_then(|last| {
                let path = profile_path(&last);
                profiles.iter().find(|p| p.path == path).cloned()
            })
            .or_else(|| profiles.first().cloned());

        if let Some(item) = target_profile {
            match read_profile_file(&item.path) {
                Ok(loaded) => {
                    initial_profile = loaded;
                    initial_selected = Some(item);
                }
                Err(e) => status_message = profile_load_failed(&item, &e),
            }
        }

        let ui_state = UiState {
            advanced_mode: user_settings.advanced_mode,
            ..UiState::default()
        };

        (
            Self {
                status_message,
                theme_mode: theme::mode_override().unwrap_or_default(),
                available_devices: Vec::new(),
                selected_device: None,
                connected_device: None,
                serial_port: None,
                device_task: None,
                tiles: initial_profile.tiles,
                selected_tile_id: None,
                dragging_tile_id: None,
                selected_component: Some(components::default_component()),
                current_profile_name: initial_profile.profile_name,
                keyboard_layout: initial_profile.keyboard_layout,
                saved_profiles: profiles,
                selected_profile: initial_selected,
                check_for_updates: user_settings.check_for_updates,
                available_update: None,
                language: user_settings.language,
                languages: i18n::available_languages(),
                flash_stage: None,
                download_port: None,
                ui: ui_state,
            },
            Task::batch([
                read_system_theme(),
                if user_settings.check_for_updates {
                    check_for_update()
                } else {
                    Task::none()
                },
            ]),
        )
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let events = match &self.serial_port {
            Some(connection) => {
                Subscription::run_with(connection.clone(), device_events).map(Message::DeviceEvent)
            }
            None => Subscription::none(),
        };
        let highlights = if self.ui.highlighted_tiles.is_empty() {
            Subscription::none()
        } else {
            iced::time::every(HIGHLIGHT_TICK).map(Message::HighlightTick)
        };
        let updates = if self.check_for_updates {
            iced::time::every(update::CHECK_INTERVAL).map(|_| Message::CheckForUpdate)
        } else {
            Subscription::none()
        };
        Subscription::batch([
            events,
            highlights,
            updates,
            iced::window::close_requests().map(Message::CloseRequested),
            if theme::mode_override().is_some() {
                Subscription::none()
            } else {
                iced::system::theme_changes().map(Message::ThemeModeChanged)
            },
        ])
    }

    // Editing

    pub fn selected_tile(&self) -> Option<&Tile> {
        let id = self.selected_tile_id.as_ref()?;
        self.tiles.iter().find(|t| t.id == *id)
    }

    fn selected_tile_mut(&mut self) -> Option<&mut Tile> {
        let id = self.selected_tile_id.clone()?;
        self.tiles.iter_mut().find(|t| t.id == id)
    }

    fn edit_macro(&mut self, function: &str, edit: impl FnOnce(&mut Macro)) {
        if let Some(tile) = self.selected_tile_mut() {
            edit(tile.functions.entry(function.to_string()).or_default());
        }
        if self
            .ui
            .macro_test
            .as_ref()
            .is_some_and(|test| test.function == function && test.state != MacroTestState::Sending)
        {
            self.ui.macro_test = None;
        }
    }

    fn edit_actions(&mut self, function: &str, edit: impl FnOnce(&mut Vec<MacroAction>)) {
        self.ui.raw_macro_input = None;
        self.edit_macro(function, |value| edit(&mut value.actions));
    }

    fn current_profile(&self) -> Profile {
        Profile {
            keyboard_layout: self.keyboard_layout,
            ..Profile::new(self.current_profile_name.clone(), self.tiles.clone())
        }
    }

    // Update

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ScanDevices => return self.handle_scan_devices(),
            Message::DeviceSelected(device) => self.selected_device = Some(device),
            Message::ConnectDevice => return self.handle_connect_device(),
            Message::DisconnectDevice => {
                if !self.is_device_busy() {
                    self.serial_port = None;
                    self.connected_device = None;
                    self.ui.highlighted_tiles.clear();
                    self.ui.macro_test = None;
                    self.status_message = tr(texts::MESSAGE_DISCONNECTED);
                }
            }
            Message::LoadConfig => return self.handle_load_config(),
            Message::SetConfig => return self.handle_set_config(),
            Message::DevicesScanned(devices, download_port) => {
                self.handle_devices_scanned(devices, download_port)
            }
            Message::DeviceConnected(device, result) => {
                self.handle_device_connected(device, result)
            }
            Message::ConfigLoaded(result) => self.handle_config_loaded(result),
            Message::ConfigSet(result) => self.handle_config_set(result),
            Message::TestMacro(function) => return self.handle_test_macro(function),
            Message::MacroTested(tile_id, function, result) => {
                self.handle_macro_tested(tile_id, function, result)
            }
            Message::DeviceTaskFailed => {
                self.device_task = None;
                if let Some(test) = &mut self.ui.macro_test
                    && test.state == MacroTestState::Sending
                {
                    test.state = MacroTestState::Failed(tr(texts::ERROR_UNEXPECTED));
                }
                self.status_message = tr(texts::MESSAGE_ACCESS_FAILED);
            }
            Message::UpdateFirmware => return self.handle_update_firmware(),
            Message::Flash(FlashEvent::Progress(stage)) => self.flash_stage = Some(stage),
            Message::Flash(FlashEvent::Finished(result)) => {
                return self.handle_flash_finished(result);
            }
            Message::DeviceEvent(event) => self.handle_device_event(event, Instant::now()),
            Message::HighlightTick(now) => {
                self.ui.highlighted_tiles.retain(|(_, until)| *until > now);
            }
            Message::CheckForUpdate => return self.handle_check_for_update(),
            Message::UpdateChecked(result) => self.handle_update_checked(result),
            Message::UpdateCheckToggled(enabled) => {
                return self.handle_update_check_toggled(enabled);
            }
            Message::LanguageSelected(language) => self.handle_language_selected(language),
            Message::CloseRequested(id) => return read_window(id),
            Message::ThemeModeChanged(mode) => self.theme_mode = mode,
            Message::WindowRead(id, geometry) => {
                if let Some(geometry) = geometry {
                    window_state::save_window_geometry(&geometry);
                }
                return iced::window::close(id);
            }
            Message::OpenReleasePage => {
                if let Some(release) = &self.available_update {
                    update::open_in_browser(&release.url);
                }
            }
            Message::ProfileSelected(profile) => self.handle_profile_selected(profile),
            Message::SaveCurrentProfile => self.handle_save_profile(),
            Message::NewProfile => self.handle_new_profile(),
            Message::ProfileNameChanged(name) => {
                self.current_profile_name = name;
                self.ui.pending_overwrite = false;
            }
            Message::ImportProfile => return self.handle_import_profile(),
            Message::ExportProfile => return self.handle_export_profile(),
            Message::OpenProfilesFolder => {
                if let Err(e) = system_open::open(profiles_dir().as_os_str()) {
                    self.status_message = format_text(
                        texts::MESSAGE_FOLDER_OPEN_FAILED,
                        &[("error", &e.to_string())],
                    );
                }
            }
            Message::ImportFileChosen(result) => self.handle_import_file_chosen(result),
            Message::ExportFileChosen(result) => self.handle_export_file_chosen(result),
            Message::CanvasEvent(event) => self.handle_canvas_event(event),
            Message::ComponentSelected(component) => self.selected_component = Some(component),
            Message::KeyboardLayoutSelected(layout) => self.keyboard_layout = layout,
            Message::AddTile => self.handle_add_tile(),
            Message::SelectTile(id) => {
                self.selected_tile_id = Some(id);
                self.ui.expanded_functions.clear();
                self.ui.raw_macro_input = None;
            }
            Message::UpdateTileName(name) => {
                if let Some(tile) = self.selected_tile_mut() {
                    tile.display_name = name;
                }
            }
            Message::UpdateTilePin(role, pin) => {
                if let Some(tile) = self.selected_tile_mut() {
                    tile.set_pin(&role, pin);
                }
            }
            Message::UpdateParameter(id, value) => {
                if let Some(tile) = self.selected_tile_mut() {
                    let accepted = tile
                        .component()
                        .and_then(|component| component.parameter(&id))
                        .is_some_and(|parameter| parameter.accepts(&value));
                    if accepted {
                        tile.parameters.insert(id, value);
                    }
                }
            }
            Message::ToggleFunctionSection(function) => {
                if self.ui.expanded_functions.contains(&function) {
                    self.ui.expanded_functions.retain(|s| s != &function);
                } else {
                    self.ui.expanded_functions.push(function);
                }
            }
            Message::DeleteSelectedTile => {
                if let Some(id) = self.selected_tile_id.take() {
                    self.tiles.retain(|t| t.id != id);
                    self.ui.expanded_functions.clear();
                    self.ui.raw_macro_input = None;
                    if self
                        .ui
                        .macro_test
                        .as_ref()
                        .is_some_and(|test| test.tile_id == id)
                    {
                        self.ui.macro_test = None;
                    }
                    self.status_message = tr(texts::MESSAGE_TILE_REMOVED);
                }
            }
            Message::MacroKeySelected(key) => self.ui.selected_macro_key = key,
            Message::MacroDelayChanged(val) => self.ui.macro_delay_input = val,
            Message::MediaActionSelected(action) => self.ui.selected_media_action = action,
            Message::MacroTextChanged(text_val) => self.ui.macro_text_input = text_val,
            Message::PresetSelected(preset_name) => self.ui.selected_preset = preset_name,
            Message::AdvancedModeToggled(val) => {
                self.ui.advanced_mode = val;
                self.persist_preferences();
            }
            Message::RawMacroChanged(function, raw) => {
                if let Ok(parsed) = serde_json::from_str::<Macro>(&raw) {
                    self.edit_macro(&function, |value| *value = parsed);
                }
                self.ui.raw_macro_input = Some((function, raw));
            }
            Message::AddMacroAction(function, action) => {
                self.edit_actions(&function, |actions| actions.push(action));
            }
            Message::RemoveMacroAction(function, index) => {
                self.edit_actions(&function, |actions| {
                    if index < actions.len() {
                        actions.remove(index);
                    }
                });
            }
            Message::MoveMacroActionUp(function, index) => {
                self.edit_actions(&function, |actions| {
                    if index > 0 && index < actions.len() {
                        actions.swap(index, index - 1);
                    }
                });
            }
            Message::MoveMacroActionDown(function, index) => {
                self.edit_actions(&function, |actions| {
                    if index + 1 < actions.len() {
                        actions.swap(index, index + 1);
                    }
                });
            }
            Message::ApplyPreset(function, preset) => {
                self.ui.raw_macro_input = None;
                let layout = self.keyboard_layout;
                self.edit_macro(&function, |value| *value = preset.to_macro(layout));
            }
        }
        Task::none()
    }

    // Canvas

    fn handle_canvas_event(&mut self, event: canvas::CanvasMessage) {
        match event {
            canvas::CanvasMessage::SelectAndDrag(maybe_id) => {
                self.selected_tile_id = maybe_id.clone();
                self.dragging_tile_id = maybe_id;
                self.ui.expanded_functions.clear();
                self.ui.raw_macro_input = None;
            }
            canvas::CanvasMessage::DragPosition(x, y) => {
                if let Some(id) = &self.dragging_tile_id
                    && let Some(tile) = self.tiles.iter_mut().find(|t| t.id == *id)
                {
                    tile.x = x;
                    tile.y = y;
                }
            }
            canvas::CanvasMessage::EndDrag => {
                self.dragging_tile_id = None;
            }
        }
    }

    fn handle_add_tile(&mut self) {
        let component = self
            .selected_component
            .unwrap_or_else(components::default_component);
        let new_id = next_tile_id(&self.tiles);
        let new_tile = Tile::new(
            component,
            self.keyboard_layout,
            new_id.clone(),
            format!("{} {}", component, self.tiles.len() + 1),
            60.0,
            60.0,
        );

        self.tiles.push(new_tile);
        self.selected_tile_id = Some(new_id);
        self.ui.expanded_functions.clear();
        self.ui.raw_macro_input = None;
        self.status_message = tr(texts::MESSAGE_TILE_ADDED);
    }

    // View

    pub fn theme(&self) -> iced::Theme {
        theme::app_theme(self.theme_mode)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = column![
            view_header(self),
            view_workspace(self),
            view_status_bar(self)
        ]
        .spacing(12);

        container(content.padding([12, 16]))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

// Helpers

fn ready_message() -> String {
    format_text(texts::MESSAGE_READY, &[("button", &tr(texts::DEVICE_SCAN))])
}

fn next_tile_id(tiles: &[Tile]) -> String {
    (tiles.len() + 1..)
        .map(|number| format!("tile_{number}"))
        .find(|id| tiles.iter().all(|tile| &tile.id != id))
        .unwrap_or_default()
}

fn read_system_theme() -> Task<Message> {
    if theme::mode_override().is_some() {
        Task::none()
    } else {
        iced::system::theme().map(Message::ThemeModeChanged)
    }
}

fn read_window(id: iced::window::Id) -> Task<Message> {
    iced::window::position(id).then(move |position| {
        iced::window::size(id).then(move |size| {
            iced::window::is_maximized(id).then(move |maximized| {
                iced::window::raw_id::<Message>(id).map(move |raw_id| {
                    let previous = window_state::load_window_geometry();
                    let geometry =
                        window_state::geometry(position, size, maximized, raw_id, previous);
                    Message::WindowRead(id, geometry)
                })
            })
        })
    })
}

#[cfg(test)]
mod tests;
