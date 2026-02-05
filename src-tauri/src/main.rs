// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gtk::prelude::*;
use libhandy::prelude::*; // Import Libhandy traits
                          // use gtk::HeaderBar; // Removed to avoid conflict with libhandy
use serde_json::json;

use tauri::{Manager, WebviewWindowBuilder, WindowBuilder};

const MAIN_WINDOW_LABEL: &str = "main";

const SPOOFED_PLATFORM: &str = "Linux x86_64";
const SPOOFED_VENDOR: &str = "Ubuntu";

#[tauri::command]
fn open_settings_window(app: tauri::AppHandle) -> Result<(), String> {
    let _ = WindowBuilder::new(&app, "settings_window")
        .title("Settings")
        .inner_size(400.0, 300.0)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn toggle_always_on_top(window: tauri::Window) -> Result<bool, String> {
    let current = window.is_always_on_top().unwrap_or(false);
    window
        .set_always_on_top(!current)
        .map_err(|e| e.to_string())?;
    Ok(!current)
}

#[tauri::command]
fn close_app() {
    std::process::exit(0);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            open_settings_window,
            toggle_always_on_top,
            close_app
        ])
        .setup(|app| {
            // System Tray Setup
            let quit_i = tauri::menu::MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)
                .expect("failed to create quit menu item");
            let show_i =
                tauri::menu::MenuItem::with_id(app, "show", "Show Leaf Chat", true, None::<&str>)
                    .expect("failed to create show menu item");
            let menu = tauri::menu::Menu::with_items(app, &[&show_i, &quit_i])
                .expect("failed to create tray menu");

            // Load and decode logo manually
            let logo_bytes = include_bytes!("../icons/icon.png");
            let image = image::load_from_memory(logo_bytes).expect("failed to decode icon");
            let rgba = image.to_rgba8();
            let (width, height) = rgba.dimensions();
            let rgba_vec = rgba.into_raw();

            let tray_icon_img = tauri::image::Image::new_owned(rgba_vec, width, height);

            let _tray = tauri::tray::TrayIconBuilder::new()
                .icon(tray_icon_img)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app);

            // Accessing main_window moved from ensure_main_window call
            let main_window = ensure_main_window(app)?;
            let main_window_clone = main_window.clone();

            // Prevent Window Close (Minimize to Tray)
            main_window.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = main_window_clone.hide();
                }
            });

            let gtk_window = main_window.gtk_window().expect("failed to get gtk window");

            // Initialize Libhandy
            libhandy::init();

            // Inject Custom CSS for Light Header Bar
            let provider = gtk::CssProvider::new();
            provider
                .load_from_data(
                    b"
                headerbar {
                    background: #212223;
                    color: #f6f6f6;
                    box-shadow: none;
                    border-bottom: 1px solid #2e3436;
                }
                window decoration {
                    box-shadow: none;
                }
                ",
                )
                .expect("Failed to load CSS");

            if let Some(screen) = gtk::gdk::Screen::default() {
                gtk::StyleContext::add_provider_for_screen(
                    &screen,
                    &provider,
                    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
            }

            let header_bar = libhandy::HeaderBar::new();
            header_bar.set_show_close_button(true);
            header_bar.set_title(Some("🍀 Leaf Chat 🍀"));

            gtk_window.set_titlebar(Some(&header_bar));
            gtk_window.show_all();

            #[cfg(target_os = "linux")]
            {
                use webkit2gtk::{PermissionRequestExt, WebViewExt};

                let _ = main_window.with_webview(|webview| {
                    let webview = webview.inner();
                    webview.connect_permission_request(move |_, request| {
                        if let Some(req) =
                            request.downcast_ref::<webkit2gtk::UserMediaPermissionRequest>()
                        {
                            req.allow();
                            return true;
                        }
                        false
                    });
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn ensure_main_window(app: &tauri::App) -> tauri::Result<tauri::WebviewWindow> {
    let mut window_config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == MAIN_WINDOW_LABEL)
        .cloned()
        .ok_or(tauri::Error::InvalidWindowHandle)?;

    let user_agent = get_device_user_agent();
    window_config.user_agent = Some(user_agent.clone());

    WebviewWindowBuilder::from_config(app, &window_config)?
        .initialization_script(build_navigator_spoof_script(user_agent))
        .initialization_script(build_notification_polyfill_script())
        .build()
}

fn build_navigator_spoof_script(spoofed_user_agent: String) -> String {
    let user_agent_literal =
        serde_json::to_string(&spoofed_user_agent).expect("user agent should serialize");
    let platform_literal =
        serde_json::to_string(SPOOFED_PLATFORM).expect("platform should serialize");
    let vendor_literal = serde_json::to_string(SPOOFED_VENDOR).expect("vendor should serialize");
    let user_agent_data = json!({
        "brands": [
            { "brand": "Chromium", "version": "131" },
            { "brand": "Google Chrome", "version": "131" },
            { "brand": "Not:A-Brand", "version": "99" }
        ],
        "mobile": false,
        "platform": "Linux"
    })
    .to_string();
    let user_agent_data_literal =
        serde_json::to_string(&user_agent_data).expect("user agent data should serialize");

    format!(
        r#"(function() {{
  if (window.location.hostname !== "web.whatsapp.com") {{
    return;
  }}

  const overrideProp = (target, key, value) => {{
    if (!target) {{
      return;
    }}
    try {{
      Object.defineProperty(target, key, {{
        configurable: true,
        get: () => value
      }});
    }} catch (_) {{
      try {{
        target[key] = value;
      }} catch (_) {{}}
    }}
  }};

  const spoofedUA = {user_agent_literal};
  const spoofedPlatform = {platform_literal};
  const spoofedVendor = {vendor_literal};
  const spoofedUAData = JSON.parse({user_agent_data_literal});

  const proto = window.Navigator && window.Navigator.prototype ? window.Navigator.prototype : null;
  overrideProp(proto, "userAgent", spoofedUA);
  overrideProp(proto, "platform", spoofedPlatform);
  overrideProp(proto, "vendor", spoofedVendor);
  if (proto && "userAgentData" in proto) {{
    overrideProp(proto, "userAgentData", spoofedUAData);
  }}

  overrideProp(window.navigator, "userAgent", spoofedUA);
  overrideProp(window.navigator, "platform", spoofedPlatform);
  overrideProp(window.navigator, "vendor", spoofedVendor);
  if ("userAgentData" in window.navigator) {{
    overrideProp(window.navigator, "userAgentData", spoofedUAData);
  }}
}})();"#
    )
}

fn build_notification_polyfill_script() -> String {
    r#"
(function() {
  if (!window.__TAURI__) return;
  
  const invoke = window.__TAURI__.core.invoke;
  
  window.Notification = class {
    static permission = 'default';
    
    constructor(title, options) {
      this.title = title;
      this.body = options?.body || '';
      this.icon = options?.icon || '';
      
      invoke('plugin:notification|notify', {
        options: {
          title: this.title,
          body: this.body,
          icon: this.icon,
        }
      });
    }
    
    static async requestPermission() {
      const permission = await invoke('plugin:notification|request_permission');
      window.Notification.permission = permission;
      return permission;
    }
  };
})();
"#
    .to_string()
}

fn get_device_user_agent() -> String {
    let info = os_info::get();
    let distro = info.os_type().to_string(); // e.g., "Ubuntu", "Fedora", "Linux"

    // Fallback if distro string is empty or weird
    let distro_str = if distro.is_empty() {
        "Linux".to_string()
    } else {
        distro
    };

    // Construct the UA string
    // Format: Mozilla/5.0 (X11; <Distro>; Linux x86_64) ... LeafChat/2.2.0
    format!(
        "Mozilla/5.0 (X11; {}; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.6778.85 Safari/537.36 LeafChat/2.2.0",
        distro_str
    )
}
