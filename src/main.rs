/// evglow — broadcast live key-press state from the kernel to the browser.
///
/// Reads keyboard events directly from /dev/input via evdev (no X11/Wayland),
/// maintains a set of currently-held keys, and serves them over WebSocket.
///
/// WebSocket protocol (JSON, port 7331):
///   on connect : {"type":"snapshot","keys":["KEY_A","KEY_LEFTSHIFT",...]}
///   on press   : {"type":"press",   "key":"KEY_A"}
///   on release : {"type":"release", "key":"KEY_A"}
///
/// HTTP GET /   → built-in virtual keyboard UI (good as OBS browser source)
/// HTTP GET /ws → WebSocket upgrade endpoint

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    thread,
};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use evdev::{Device, EventType, KeyCode};
use serde::Serialize;
use tokio::sync::broadcast;

const PORT: u16 = 7331;
const BROADCAST_CAPACITY: usize = 512;

static INDEX_HTML: &str = include_str!("web/index.html");

// ---------------------------------------------------------------------------
// Protocol types
// ---------------------------------------------------------------------------

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum KeyEvent {
    Snapshot { keys: Vec<String> },
    Press { key: String },
    Release { key: String },
}

// ---------------------------------------------------------------------------
// Shared application state
// ---------------------------------------------------------------------------

struct AppState {
    /// Currently held keys.
    keys: Mutex<HashSet<String>>,
    /// Channel for pushing serialised JSON events to all WebSocket clients.
    tx: broadcast::Sender<String>,
}

// ---------------------------------------------------------------------------
// evdev keyboard discovery (mirrors cs2-strafe: exclude virtual devices)
// ---------------------------------------------------------------------------

fn find_keyboards() -> Vec<Device> {
    evdev::enumerate()
        .filter_map(|(_, device)| {
            // Exclude virtual / uinput devices to prevent feedback loops.
            match device.physical_path() {
                None | Some("") => return None,
                Some(p) if p.contains("uinput") => return None,
                _ => {}
            }
            if !device.supported_events().contains(EventType::KEY) {
                return None;
            }
            let keys = device.supported_keys().unwrap_or_default();
            if !keys.contains(KeyCode::KEY_A) || !keys.contains(KeyCode::KEY_SPACE) {
                return None;
            }
            Some(device)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Per-keyboard blocking reader (runs in its own OS thread)
// ---------------------------------------------------------------------------

fn spawn_keyboard_reader(mut device: Device, state: Arc<AppState>) {
    let name = device.name().unwrap_or("<unknown>").to_owned();
    thread::spawn(move || {
        eprintln!("evglow: watching keyboard \"{}\"", name);
        loop {
            let events = match device.fetch_events() {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("evglow: read error on \"{}\": {}", name, e);
                    break;
                }
            };
            for ev in events {
                if ev.event_type() != EventType::KEY {
                    continue;
                }
                let value = ev.value();
                // 0 = release, 1 = press, 2 = auto-repeat (ignored)
                if value != 0 && value != 1 {
                    continue;
                }
                let key = format!("{:?}", KeyCode(ev.code()));
                let event = if value == 1 {
                    state.keys.lock().unwrap().insert(key.clone());
                    KeyEvent::Press { key }
                } else {
                    state.keys.lock().unwrap().remove(&key);
                    KeyEvent::Release { key }
                };
                // Ignore send errors — no subscribers is fine.
                let _ = state.tx.send(serde_json::to_string(&event).unwrap());
            }
        }
    });
}

// ---------------------------------------------------------------------------
// HTTP handlers
// ---------------------------------------------------------------------------

async fn serve_ui() -> impl IntoResponse {
    Html(INDEX_HTML)
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    // 1. Send a full snapshot so the client starts in sync.
    let current: Vec<String> = state.keys.lock().unwrap().iter().cloned().collect();
    let snapshot = serde_json::to_string(&KeyEvent::Snapshot { keys: current }).unwrap();
    if socket.send(Message::Text(snapshot)).await.is_err() {
        return;
    }

    // 2. Stream subsequent events.
    let mut rx = state.tx.subscribe();
    loop {
        match rx.recv().await {
            Ok(json) => {
                if socket.send(Message::Text(json)).await.is_err() {
                    break;
                }
            }
            Err(broadcast::error::RecvError::Closed) => break,
            // Lagged = we dropped some events; client will resync on next connect.
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() {
    let keyboards = find_keyboards();
    if keyboards.is_empty() {
        eprintln!(
            "evglow: no keyboards found.\n\
             Try: sudo evglow\n\
             Or:  sudo usermod -aG input $USER  (then log out and back in)"
        );
        std::process::exit(1);
    }

    let (tx, _) = broadcast::channel(BROADCAST_CAPACITY);
    let state = Arc::new(AppState {
        keys: Mutex::new(HashSet::new()),
        tx,
    });

    for keyboard in keyboards {
        spawn_keyboard_reader(keyboard, Arc::clone(&state));
    }

    let app = Router::new()
        .route("/", get(serve_ui))
        .route("/ws", get(ws_handler))
        .with_state(Arc::clone(&state));

    let addr = format!("0.0.0.0:{PORT}");
    eprintln!("evglow: UI  → http://127.0.0.1:{PORT}");
    eprintln!("evglow: WS  → ws://127.0.0.1:{PORT}/ws");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
