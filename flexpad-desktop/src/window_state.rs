use iced::{Point, Size};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::OnceLock;

use crate::config::{app_dirs, write_atomically};

// Constants

pub const MIN_WINDOW_SIZE: Size = Size::new(1060.0, 640.0);

// A restored window counts as visible while its title bar is on a monitor, so it can be dragged.
#[cfg(windows)]
const TITLE_BAR_HEIGHT: i32 = 32;

// Types

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScreenRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowGeometry {
    // Older versions need x and y to read the file; the position is restored from screen_rect.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub maximized: bool,
    #[serde(default)]
    pub screen_rect: Option<ScreenRect>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StartPosition {
    Centered,
    // Top left corner of the window frame in screen pixels.
    At { x: i32, y: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InitialWindow {
    pub size: Size,
    pub position: StartPosition,
    pub maximized: bool,
}

// Restore

pub fn initial_window(saved: Option<WindowGeometry>) -> InitialWindow {
    initial_window_with(saved, is_on_screen)
}

pub fn initial_window_with(
    saved: Option<WindowGeometry>,
    is_on_screen: impl Fn(Option<ScreenRect>) -> Option<bool>,
) -> InitialWindow {
    let default = InitialWindow {
        size: MIN_WINDOW_SIZE,
        position: StartPosition::Centered,
        maximized: false,
    };
    let Some(saved) = saved else {
        return default;
    };
    if !saved.width.is_finite() || !saved.height.is_finite() {
        return default;
    }
    let size = Size::new(
        saved.width.max(MIN_WINDOW_SIZE.width),
        saved.height.max(MIN_WINDOW_SIZE.height),
    );
    let corner = saved.screen_rect.map(|rect| StartPosition::At {
        x: rect.left,
        y: rect.top,
    });
    match (is_on_screen(saved.screen_rect), corner) {
        (Some(true), Some(position)) => InitialWindow {
            size,
            position,
            maximized: saved.maximized,
        },
        (None, _) => InitialWindow {
            size,
            maximized: saved.maximized,
            ..default
        },
        _ => default,
    }
}

// iced converts a specific position with the scale factor of the monitor that Windows first
// creates the window on, which is not known beforehand, so a window from a monitor with another
// scale would open elsewhere. A position from a function is converted with the scale factor of
// the primary monitor instead and then placed in pixels. iced only takes a function pointer for
// it, hence the static.
static START_POINT: OnceLock<Point> = OnceLock::new();

pub fn window_position(position: StartPosition) -> iced::window::Position {
    match position {
        StartPosition::Centered => iced::window::Position::Centered,
        StartPosition::At { x, y } => {
            let _ = START_POINT.set(point_on_primary_monitor(x, y, primary_scale_factor()));
            iced::window::Position::SpecificWith(start_point)
        }
    }
}

fn start_point(_window: Size, _monitor: Size) -> Point {
    START_POINT.get().copied().unwrap_or(Point::ORIGIN)
}

// The primary monitor always starts at the origin of the screen coordinates.
fn point_on_primary_monitor(x: i32, y: i32, scale_factor: f64) -> Point {
    Point::new(
        (f64::from(x) / scale_factor) as f32,
        (f64::from(y) / scale_factor) as f32,
    )
}

// Save

pub fn geometry(
    position: Option<Point>,
    size: Size,
    maximized: bool,
    raw_id: u64,
    previous: Option<WindowGeometry>,
) -> Option<WindowGeometry> {
    if maximized {
        return previous.map(|previous| WindowGeometry {
            maximized: true,
            ..previous
        });
    }
    let position = position?;
    Some(WindowGeometry {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
        maximized: false,
        screen_rect: screen_rect(raw_id),
    })
}

// Storage

pub fn load_window_geometry() -> Option<WindowGeometry> {
    let content = fs::read_to_string(app_dirs().window()).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn save_window_geometry(geometry: &WindowGeometry) {
    let path = app_dirs().window();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(geometry) {
        let _ = write_atomically(&path, json.as_bytes());
    }
}

// Platform

#[cfg(windows)]
fn screen_rect(raw_id: u64) -> Option<ScreenRect> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

    let mut rect = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let found = unsafe { GetWindowRect(raw_id as _, &mut rect) } != 0;
    found.then_some(ScreenRect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    })
}

#[cfg(not(windows))]
fn screen_rect(_raw_id: u64) -> Option<ScreenRect> {
    None
}

#[cfg(windows)]
fn is_on_screen(rect: Option<ScreenRect>) -> Option<bool> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromRect};

    let rect = rect?;
    let title_bar = RECT {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.top + TITLE_BAR_HEIGHT,
    };
    Some(!unsafe { MonitorFromRect(&title_bar, MONITOR_DEFAULTTONULL) }.is_null())
}

#[cfg(not(windows))]
fn is_on_screen(_rect: Option<ScreenRect>) -> Option<bool> {
    None
}

#[cfg(windows)]
fn primary_scale_factor() -> f64 {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

    const BASE_DPI: u32 = 96;
    let monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    let (mut dpi_x, mut dpi_y) = (BASE_DPI, BASE_DPI);
    let result = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    if result < 0 || dpi_x == 0 {
        return 1.0;
    }
    f64::from(dpi_x) / f64::from(BASE_DPI)
}

#[cfg(not(windows))]
fn primary_scale_factor() -> f64 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved() -> WindowGeometry {
        WindowGeometry {
            x: 100.0,
            y: 50.0,
            width: 1300.0,
            height: 800.0,
            maximized: false,
            screen_rect: Some(ScreenRect {
                left: 100,
                top: 50,
                right: 1400,
                bottom: 850,
            }),
        }
    }

    // Restore

    #[test]
    fn first_start_is_centered_at_the_minimum_size() {
        let window = initial_window_with(None, |_| Some(true));

        assert_eq!(window.size, MIN_WINDOW_SIZE);
        assert_eq!(window.position, StartPosition::Centered);
        assert!(!window.maximized);
    }

    #[test]
    fn a_visible_window_comes_back_where_it_was() {
        let window = initial_window_with(Some(saved()), |_| Some(true));

        assert_eq!(window.size, Size::new(1300.0, 800.0));
        assert_eq!(window.position, StartPosition::At { x: 100, y: 50 });
    }

    #[test]
    fn the_position_comes_from_the_screen_rectangle_not_the_scaled_one() {
        // Closed on a monitor with 150 % to the right of a 3840 px wide one: iced reports the
        // position divided by 1.5, the screen rectangle has the real pixels.
        let geometry = WindowGeometry {
            x: 2800.0,
            y: 133.3,
            screen_rect: Some(ScreenRect {
                left: 4200,
                top: 200,
                right: 5500,
                bottom: 1000,
            }),
            ..saved()
        };

        let window = initial_window_with(Some(geometry), |_| Some(true));

        assert_eq!(window.position, StartPosition::At { x: 4200, y: 200 });
    }

    #[test]
    fn start_points_land_on_the_same_pixels_for_every_primary_scale() {
        // iced multiplies the point with the scale factor of the primary monitor and rounds.
        let placed = |point: Point, scale: f64| {
            (
                (f64::from(point.x) * scale).round() as i32,
                (f64::from(point.y) * scale).round() as i32,
            )
        };
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 3.0, 3.5] {
            for (x, y) in [
                (0, 0),
                (4200, 200),
                (-1500, 100),
                (7679, 4319),
                (-3840, -2160),
            ] {
                let point = point_on_primary_monitor(x, y, scale);
                assert_eq!(placed(point, scale), (x, y), "scale {scale}");
            }
        }
    }

    #[test]
    fn centered_windows_stay_centered() {
        assert!(matches!(
            window_position(StartPosition::Centered),
            iced::window::Position::Centered
        ));
    }

    #[test]
    fn a_window_off_screen_falls_back_to_the_default() {
        let window = initial_window_with(Some(saved()), |_| Some(false));

        assert_eq!(window.size, MIN_WINDOW_SIZE);
        assert_eq!(window.position, StartPosition::Centered);
    }

    #[test]
    fn without_a_screen_rectangle_the_window_is_centered() {
        let geometry = WindowGeometry {
            screen_rect: None,
            ..saved()
        };
        let window = initial_window_with(Some(geometry), |rect| {
            if rect.is_some() {
                Some(true)
            } else {
                Some(false)
            }
        });

        assert_eq!(window.position, StartPosition::Centered);
    }

    #[test]
    fn sizes_below_the_minimum_or_invalid_are_corrected() {
        let small = WindowGeometry {
            width: 200.0,
            height: f32::NAN,
            ..saved()
        };
        assert_eq!(
            initial_window_with(Some(small), |_| Some(true)).size,
            MIN_WINDOW_SIZE
        );

        let narrow = WindowGeometry {
            width: 200.0,
            ..saved()
        };
        assert_eq!(
            initial_window_with(Some(narrow), |_| Some(true)).size,
            Size::new(MIN_WINDOW_SIZE.width, 800.0)
        );
    }

    #[test]
    fn a_maximized_window_opens_maximized() {
        let geometry = WindowGeometry {
            maximized: true,
            ..saved()
        };

        assert!(initial_window_with(Some(geometry), |_| Some(true)).maximized);
        assert!(!initial_window_with(Some(geometry), |_| Some(false)).maximized);
    }

    #[test]
    fn without_a_screen_check_only_the_size_is_restored() {
        let window = initial_window_with(Some(saved()), |_| None);

        assert_eq!(window.size, Size::new(1300.0, 800.0));
        assert_eq!(window.position, StartPosition::Centered);
    }

    // Save

    #[test]
    fn maximizing_keeps_the_previous_normal_size() {
        let geometry = geometry(
            Some(Point::new(0.0, 0.0)),
            Size::new(3000.0, 2000.0),
            true,
            0,
            Some(saved()),
        );

        assert_eq!(
            geometry,
            Some(WindowGeometry {
                maximized: true,
                ..saved()
            })
        );
    }

    #[test]
    fn a_normal_window_stores_position_and_size() {
        let geometry = geometry(
            Some(Point::new(10.0, 20.0)),
            Size::new(1200.0, 700.0),
            false,
            0,
            None,
        )
        .unwrap();

        assert_eq!((geometry.x, geometry.y), (10.0, 20.0));
        assert_eq!((geometry.width, geometry.height), (1200.0, 700.0));
        assert!(!geometry.maximized);
    }

    #[test]
    fn settings_without_screen_rectangle_still_load() {
        let geometry: WindowGeometry =
            serde_json::from_str(r#"{"x":1,"y":2,"width":1100,"height":700}"#).unwrap();

        assert_eq!(geometry.screen_rect, None);
        assert!(!geometry.maximized);
    }
}
