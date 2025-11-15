use tauri::{
    Manager, AppHandle, PhysicalPosition, PhysicalSize, LogicalPosition,
    tray::{TrayIconBuilder, TrayIconEvent},
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::thread;
use mouse_position::mouse_position::{Mouse};

// Track mouse proximity check thread
static PROXIMITY_THREAD_RUNNING: Mutex<bool> = Mutex::new(false);

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn close_widget(app: AppHandle) {
    if let Some(window) = app.get_webview_window("tray_widget") {
        let _ = window.hide();
        // Stop proximity checking when manually closed
        if let Ok(mut running) = PROXIMITY_THREAD_RUNNING.lock() {
            *running = false;
        }
    }
}

fn start_proximity_check(app: AppHandle) {
    // Check if already running
    if let Ok(mut running) = PROXIMITY_THREAD_RUNNING.lock() {
        if *running {
            return;
        }
        *running = true;
    }

    thread::spawn(move || {
        const PROXIMITY_THRESHOLD: f64 = 150.0; // pixels
        const CHECK_INTERVAL: Duration = Duration::from_millis(100);
        
        loop {
            // Check if we should stop
            if let Ok(running) = PROXIMITY_THREAD_RUNNING.lock() {
                if !*running {
                    break;
                }
            }

            thread::sleep(CHECK_INTERVAL);

            // Get window and check if visible
            let window = match app.get_webview_window("tray_widget") {
                Some(w) => w,
                None => continue,
            };

            let is_visible = window.is_visible().unwrap_or(false);
            if !is_visible {
                // Stop checking if window is hidden
                if let Ok(mut running) = PROXIMITY_THREAD_RUNNING.lock() {
                    *running = false;
                }
                break;
            }

            // Get window position and size
            let window_pos = match window.outer_position() {
                Ok(pos) => pos,
                Err(_) => continue,
            };
            let window_size = match window.outer_size() {
                Ok(size) => size,
                Err(_) => continue,
            };

            // Get global cursor position
            let (cursor_x, cursor_y) = match Mouse::get_mouse_position() {
                Mouse::Position { x, y } => (x as f64, y as f64),
                Mouse::Error => {
                    // If we can't get cursor position, continue checking
                    continue;
                }
            };

            // Calculate window bounds
            let win_x = window_pos.x as f64;
            let win_y = window_pos.y as f64;
            let win_width = window_size.width as f64;
            let win_height = window_size.height as f64;

            // Calculate distance to nearest edge of window
            let dx = if cursor_x < win_x {
                win_x - cursor_x
            } else if cursor_x > win_x + win_width {
                cursor_x - (win_x + win_width)
            } else {
                0.0
            };

            let dy = if cursor_y < win_y {
                win_y - cursor_y
            } else if cursor_y > win_y + win_height {
                cursor_y - (win_y + win_height)
            } else {
                0.0
            };

            let distance = (dx * dx + dy * dy).sqrt();

            // Hide window if mouse is too far away
            if distance > PROXIMITY_THRESHOLD {
                let _ = window.hide();
                if let Ok(mut running) = PROXIMITY_THREAD_RUNNING.lock() {
                    *running = false;
                }
                break;
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, close_widget])
        .setup(|app| {
            // Build the tray icon
            let _tray = TrayIconBuilder::new()
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: tauri::tray::MouseButton::Left, button_state: tauri::tray::MouseButtonState::Up, rect, .. } = event {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("tray_widget") {
                            match window.is_visible() {
                                Ok(true) => {
                                    let _ = window.hide();
                                }
                                Ok(false) | Err(_) => {
                                    // Position the window above the system tray icon
                                    let window_size = window.outer_size().unwrap_or(PhysicalSize::new(360, 480));
                                    
                                    // Get tray icon position and size
                                    let tray_x = rect.position.to_logical::<f64>(1.0).x as i32;
                                    let tray_y = rect.position.to_logical::<f64>(1.0).y as i32;
                                    let tray_width = rect.size.to_logical::<f64>(1.0).width as i32;
                                    let tray_height = rect.size.to_logical::<f64>(1.0).height as i32;
                                    
                                    // Center the widget horizontally relative to tray icon
                                    let x = tray_x + (tray_width / 2) - (window_size.width as i32 / 2);
                                    
                                    // Position vertically based on platform
                                    let y = if cfg!(target_os = "macos") {
                                        tray_y + tray_height // macOS: tray is at top, place below
                                    } else {
                                        tray_y - window_size.height as i32 // Windows/Linux: place above
                                    };
                                    
                                    let _ = window.set_position(PhysicalPosition::new(x, y));
                                    let _ = window.show();
                                    let _ = window.set_focus();
                                    
                                    // Start proximity checking thread
                                    start_proximity_check(app.clone());
                                }
                            }
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
