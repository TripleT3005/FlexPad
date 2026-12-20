#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod canvas;
mod components;
mod config;
mod constants;
mod device;
mod file_dialog;
mod flasher;
mod i18n;
mod icon;
mod keys;
#[cfg(test)]
mod layout_list;
mod macros;
mod profile;
mod release;
mod system_open;
mod system_theme;
mod texts;
mod theme;
mod ui;
mod update;
mod window_state;

use app::FlexPadApp;
#[cfg(windows)]
use windows_sys::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
};

// Constants

const WINDOW_ICON_SIZE: u16 = 64;

// Entry point

fn main() -> iced::Result {
    // wgpu and ash load d3d12.dll, dxcompiler.dll, vulkan-1.dll and others at runtime with the
    // default search order, which starts next to the exe; /DEPENDENTLOADFLAG only covers static
    // imports. Restricting the process default makes those loads use System32 only.
    #[cfg(windows)]
    unsafe {
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
    let icon = iced::window::icon::from_rgba(
        icon::icon_pixels(WINDOW_ICON_SIZE),
        u32::from(WINDOW_ICON_SIZE),
        u32::from(WINDOW_ICON_SIZE),
    )
    .ok();
    let window = window_state::initial_window(window_state::load_window_geometry());

    iced::application(FlexPadApp::new, FlexPadApp::update, FlexPadApp::view)
        .title("FlexPad")
        .window(iced::window::Settings {
            icon,
            size: window.size,
            position: window_state::window_position(window.position),
            maximized: window.maximized,
            min_size: Some(window_state::MIN_WINDOW_SIZE),
            exit_on_close_request: false,
            ..iced::window::Settings::default()
        })
        .subscription(FlexPadApp::subscription)
        .theme(FlexPadApp::theme)
        .run()
}
