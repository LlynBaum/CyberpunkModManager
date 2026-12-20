use std::fs::create_dir_all;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalSize, Window, WindowEvent};

const WINDOW_STATE_FILE: &str = "window_state.json";
const DEFAULT_WIDTH: f64 = 800.0;
const DEFAULT_HEIGHT: f64 = 600.0;
const MIN_WIDTH: f64 = 400.0;
const MIN_HEIGHT: f64 = 300.0;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowState {
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            maximized: false,
        }
    }
}

impl WindowState {
    fn sanitized(self) -> Self {
        let width = if self.width.is_finite() {
            self.width.max(MIN_WIDTH)
        } else {
            DEFAULT_WIDTH
        };
        let height = if self.height.is_finite() {
            self.height.max(MIN_HEIGHT)
        } else {
            DEFAULT_HEIGHT
        };

        Self {
            width,
            height,
            maximized: self.maximized,
        }
    }
}

pub struct WindowStateStore(pub Mutex<WindowState>);

pub fn restore_window_state(app: &AppHandle) {
    let loaded = app
        .path()
        .app_config_dir()
        .ok()
        .and_then(|dir| load_window_state(&dir).ok())
        .flatten()
        .unwrap_or_default();

    app.manage(WindowStateStore(Mutex::new(loaded.clone())));

    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let mut width = loaded.width;
    let mut height = loaded.height;

    if let Ok(Some(monitor)) = window.current_monitor() {
        let scale = monitor.scale_factor();
        let monitor_size = monitor.size().to_logical::<f64>(scale);
        if monitor_size.width >= MIN_WIDTH {
            width = width.min(monitor_size.width);
        }
        if monitor_size.height >= MIN_HEIGHT {
            height = height.min(monitor_size.height);
        }
    }

    let _ = window.set_size(LogicalSize::new(width, height));

    if loaded.maximized {
        let _ = window.maximize();
    }

    let _ = window.show();
}

pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "main" {
        return;
    }

    match event {
        WindowEvent::Resized(size) => {
            update_state_on_resize(window, *size);
        }
        WindowEvent::CloseRequested { .. } => {
            persist_current_state(window);
        }
        _ => {}
    }
}

fn update_state_on_resize(window: &Window, size: PhysicalSize<u32>) {
    if size.width == 0 || size.height == 0 {
        return;
    }

    if window.is_minimized().unwrap_or(false) {
        return;
    }

    let Some(store) = window.app_handle().try_state::<WindowStateStore>() else {
        return;
    };

    let Ok(mut state) = store.0.lock() else {
        return;
    };

    if window.is_maximized().unwrap_or(false) {
        // Keep the last non-maximized width/height so unmaximizing restores it.
        state.maximized = true;
        return;
    }

    let scale = window.scale_factor().unwrap_or(1.0);
    let logical = size.to_logical::<f64>(scale);
    state.width = logical.width.max(MIN_WIDTH);
    state.height = logical.height.max(MIN_HEIGHT);
    state.maximized = false;
}

fn persist_current_state(window: &Window) {
    let app = window.app_handle();
    let Some(store) = app.try_state::<WindowStateStore>() else {
        return;
    };

    let snapshot = {
        let Ok(mut state) = store.0.lock() else {
            return;
        };
        if let Ok(maximized) = window.is_maximized() {
            state.maximized = maximized;
        }
        state.clone()
    };

    if let Ok(config_dir) = app.path().app_config_dir() {
        let _ = save_window_state(&config_dir, &snapshot);
    }
}

fn get_window_state_path(config_dir: &Path) -> PathBuf {
    config_dir.join(WINDOW_STATE_FILE)
}

fn load_window_state(config_dir: &Path) -> Result<Option<WindowState>, String> {
    let path = get_window_state_path(config_dir);
    if !path.exists() {
        return Ok(None);
    }

    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let state: WindowState = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(Some(state.sanitized()))
}

fn save_window_state(config_dir: &Path, state: &WindowState) -> Result<(), String> {
    create_dir_all(config_dir).map_err(|e| e.to_string())?;
    let path = get_window_state_path(config_dir);
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_window_state_returns_none_when_file_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let loaded = load_window_state(tmp.path()).unwrap();
        assert_eq!(loaded, None);
    }

    #[test]
    fn save_and_load_window_state_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("nested_config");
        let state = WindowState {
            width: 1280.0,
            height: 720.0,
            maximized: true,
        };

        save_window_state(&dir, &state).unwrap();
        let loaded = load_window_state(&dir).unwrap();
        assert_eq!(loaded, Some(state));
    }

    #[test]
    fn load_window_state_clamps_too_small_dimensions() {
        let tmp = tempfile::tempdir().unwrap();
        let tiny = WindowState {
            width: 50.0,
            height: 20.0,
            maximized: false,
        };

        save_window_state(tmp.path(), &tiny).unwrap();
        let loaded = load_window_state(tmp.path()).unwrap().unwrap();
        assert_eq!(loaded.width, MIN_WIDTH);
        assert_eq!(loaded.height, MIN_HEIGHT);
        assert!(!loaded.maximized);
    }
}
