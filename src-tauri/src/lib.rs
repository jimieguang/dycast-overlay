use std::{
  sync::{Arc, Mutex},
  time::Duration,
};

use futures_util::{SinkExt, StreamExt};
use tauri::{
  menu::{MenuBuilder, MenuItemBuilder},
  tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
  AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use tokio::{
  net::TcpListener,
  sync::broadcast,
};
use tokio_tungstenite::accept_async;

const BRIDGE_ADDR: &str = "127.0.0.1:17890";
const OVERLAY_LABEL: &str = "overlay";

#[derive(Clone, Default)]
struct OverlayState {
  locked: Arc<Mutex<bool>>,
}

#[tauri::command]
fn get_overlay_locked(state: tauri::State<'_, OverlayState>) -> Result<bool, String> {
  state
    .locked
    .lock()
    .map(|locked| *locked)
    .map_err(|err| err.to_string())
}

#[tauri::command]
fn set_overlay_locked(
  app: AppHandle,
  state: tauri::State<'_, OverlayState>,
  locked: bool,
) -> Result<(), String> {
  apply_overlay_lock(&app, &state, locked)
}

#[tauri::command]
fn hide_overlay_window(app: AppHandle) -> Result<(), String> {
  let window = app
    .get_webview_window(OVERLAY_LABEL)
    .ok_or_else(|| "overlay window not found".to_string())?;

  window.hide().map_err(|err| err.to_string())
}

#[tauri::command]
fn close_overlay_window(app: AppHandle) -> Result<(), String> {
  app.exit(0);
  Ok(())
}

fn apply_overlay_lock(
  app: &AppHandle,
  state: &tauri::State<'_, OverlayState>,
  locked: bool,
) -> Result<(), String> {
  let window = app
    .get_webview_window(OVERLAY_LABEL)
    .ok_or_else(|| "overlay window not found".to_string())?;

  window
    .set_ignore_cursor_events(locked)
    .map_err(|err| err.to_string())?;

  state
    .locked
    .lock()
    .map_err(|err| err.to_string())
    .map(|mut current| {
      *current = locked;
    })?;

  app.emit("overlay-lock-changed", locked)
    .map_err(|err| err.to_string())?;

  Ok(())
}

fn create_overlay_window(app: &AppHandle) -> tauri::Result<()> {
  if app.get_webview_window(OVERLAY_LABEL).is_some() {
    return Ok(());
  }

  #[cfg(debug_assertions)]
  let overlay_url = WebviewUrl::External(url::Url::parse("http://127.0.0.1:5173/overlay.html").unwrap());
  #[cfg(not(debug_assertions))]
  let overlay_url = WebviewUrl::App("overlay.html".into());

  let window = WebviewWindowBuilder::new(app, OVERLAY_LABEL, overlay_url)
    .title("DyCast Overlay")
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .resizable(true)
    .skip_taskbar(false)
    .inner_size(720.0, 640.0)
    .min_inner_size(320.0, 240.0)
    .build()?;

  let _ = window.show();

  Ok(())
}

async fn start_local_bridge() {
  let listener = match TcpListener::bind(BRIDGE_ADDR).await {
    Ok(listener) => listener,
    Err(err) => {
      eprintln!("bridge bind error: {err}");
      return;
    }
  };

  let (tx, _) = broadcast::channel::<String>(256);

  loop {
    let (stream, _) = match listener.accept().await {
      Ok(parts) => parts,
      Err(err) => {
        eprintln!("bridge accept error: {err}");
        continue;
      }
    };

    let tx = tx.clone();
    let mut rx = tx.subscribe();

    tokio::spawn(async move {
      let ws = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(err) => {
          eprintln!("bridge websocket error: {err}");
          return;
        }
      };

      let (mut writer, mut reader) = ws.split();

      let writer_task = tokio::spawn(async move {
        loop {
          match rx.recv().await {
            Ok(message) => {
              if writer
                .send(tokio_tungstenite::tungstenite::Message::Text(message.into()))
                .await
                .is_err()
              {
                break;
              }
            }
            Err(_) => break,
          }
        }
      });

      while let Some(message) = reader.next().await {
        match message {
          Ok(msg) if msg.is_text() => {
            if let Ok(text) = msg.into_text() {
              let _ = tx.send(text.to_string());
            }
          }
          Ok(_) => {}
          Err(err) => {
            eprintln!("bridge read error: {err}");
            break;
          }
        }
      }

      writer_task.abort();
    });
  }
}

fn build_tray(app: &AppHandle, state: OverlayState) -> tauri::Result<()> {
  let show_main_item = MenuItemBuilder::with_id("show_main", "显示主控制台").build(app)?;
  let toggle_overlay_item = MenuItemBuilder::with_id("toggle_overlay", "显示 / 隐藏悬浮窗").build(app)?;
  let lock_item = MenuItemBuilder::with_id("toggle_overlay_lock", "锁定 / 解锁悬浮窗").build(app)?;
  let reset_item = MenuItemBuilder::with_id("reset_overlay", "重置窗口大小").build(app)?;
  let quit_item = MenuItemBuilder::with_id("quit_app", "退出").build(app)?;

  let menu = MenuBuilder::new(app)
    .items(&[&show_main_item, &toggle_overlay_item, &lock_item, &reset_item, &quit_item])
    .build()?;

  let mut builder = TrayIconBuilder::new();
  builder = builder.show_menu_on_left_click(false).menu(&menu);

  if let Some(icon) = app.default_window_icon() {
    builder = builder.icon(icon.clone());
  }

  builder
    .on_tray_icon_event(move |tray, event| {
      if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
      } = event
      {
        let app = tray.app_handle();
        if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
          let _ = window.show();
          let _ = window.set_focus();
        }
      }
    })
    .on_menu_event(move |tray, event| {
      let app = tray.app_handle();
      match event.id.as_ref() {
        "show_main" => {
          if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
          }
        }
        "toggle_overlay" => {
          if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
            match window.is_visible() {
              Ok(true) => {
                let _ = window.hide();
              }
              Ok(false) | Err(_) => {
                let _ = window.show();
                let _ = window.set_focus();
              }
            }
          }
        }
        "toggle_overlay_lock" => {
          let next = state.locked.lock().map(|locked| !*locked).unwrap_or(false);
          let managed = app.state::<OverlayState>();
          let _ = apply_overlay_lock(&app, &managed, next);
        }
        "reset_overlay" => {
          if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize::new(720.0, 640.0)));
            let _ = window.center();
          }
        }
        "quit_app" => {
          app.exit(0);
        }
        _ => {}
      }
    })
    .build(app)?;

  Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .manage(OverlayState::default())
    .invoke_handler(tauri::generate_handler![
      get_overlay_locked,
      set_overlay_locked,
      hide_overlay_window,
      close_overlay_window
    ])
    .setup(|app| {
      if let Some(main_window) = app.get_webview_window("main") {
        let app_handle = app.handle().clone();
        let main_window_clone = main_window.clone();
        main_window.on_window_event(move |event| {
          if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = main_window_clone.hide();
            if let Some(overlay) = app_handle.get_webview_window(OVERLAY_LABEL) {
              let _ = overlay.show();
            }
          }
        });
      }

      create_overlay_window(&app.handle())?;
      build_tray(&app.handle(), app.state::<OverlayState>().inner().clone())?;

      tauri::async_runtime::spawn(async {
        start_local_bridge().await;
      });

      let app_handle = app.handle().clone();
      tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(600)).await;
        if let Some(window) = app_handle.get_webview_window(OVERLAY_LABEL) {
          let _ = window.show();
        }
      });

      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
