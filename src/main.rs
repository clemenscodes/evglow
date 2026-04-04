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
/// HTTP GET /       → built-in virtual keyboard UI (good as OBS browser source)
/// HTTP GET /ws     → WebSocket upgrade endpoint
/// HTTP GET /config → {"layout":"qwertz"} — consumed by the built-in UI

use std::{
    collections::HashSet,
    path::PathBuf,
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
    Json, Router,
};
use clap::Parser;
use evdev::{Device, EventType, KeyCode};
use serde::Serialize;
use tokio::sync::broadcast;

const BROADCAST_CAPACITY: usize = 512;

static INDEX_HTML: &str = include_str!("web/index.html");

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[derive(Parser)]
#[command(
    name = "evglow",
    about = "Broadcast live key-press state from the Linux kernel to the browser",
    long_about = None,
)]
struct Args {
    /// Explicitly watch this input device (can be repeated).
    /// When provided, auto-detection is skipped entirely.
    /// Use --list-devices to find the path for tools like xremap.
    #[arg(short, long, value_name = "PATH")]
    device: Vec<PathBuf>,

    /// Print all input devices (path, name, physical path) and exit.
    #[arg(short, long)]
    list_devices: bool,

    /// Port to listen on.
    #[arg(short, long, default_value = "7331")]
    port: u16,

    /// Keyboard layout to display in the UI.
    /// Options: qwerty, qwertz
    #[arg(short = 'L', long, default_value = "qwerty")]
    layout: String,
}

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
    keys: Mutex<HashSet<String>>,
    tx: broadcast::Sender<String>,
    layout: String,
}

// ---------------------------------------------------------------------------
// Device discovery / listing
// ---------------------------------------------------------------------------

fn list_all_devices() {
    println!(
        "{:<28} {:<40} {}",
        "PATH", "NAME", "PHYSICAL PATH"
    );
    println!("{}", "-".repeat(85));
    for (path, device) in evdev::enumerate() {
        let name = device.name().unwrap_or("<unknown>");
        let phys = device.physical_path().unwrap_or("(none)");
        let is_keyboard = device
            .supported_keys()
            .map(|k| k.contains(KeyCode::KEY_A) && k.contains(KeyCode::KEY_SPACE))
            .unwrap_or(false);
        let hint = if is_keyboard { "  ← keyboard" } else { "" };
        println!(
            "{:<28} {:<40} {}{}",
            path.display(),
            name,
            phys,
            hint
        );
    }
}

/// Auto-detect physical keyboards, excluding virtual/uinput devices.
/// When xremap (or similar) is running it grabs the physical keyboard via
/// EVIOCGRAB and creates its own virtual device — use --device to watch that.
fn find_keyboards() -> Vec<Device> {
    evdev::enumerate()
        .filter_map(|(_, device)| {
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

fn open_devices(args: &Args) -> Vec<Device> {
    if !args.device.is_empty() {
        args.device
            .iter()
            .filter_map(|path| {
                Device::open(path)
                    .map_err(|e| eprintln!("evglow: cannot open {}: {}", path.display(), e))
                    .ok()
            })
            .collect()
    } else {
        find_keyboards()
    }
}

// ---------------------------------------------------------------------------
// Per-device blocking reader (runs in its own OS thread)
// ---------------------------------------------------------------------------

fn spawn_keyboard_reader(mut device: Device, state: Arc<AppState>) {
    let name = device.name().unwrap_or("<unknown>").to_owned();
    thread::spawn(move || {
        eprintln!("evglow: watching \"{}\"", name);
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

async fn serve_config(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(serde_json::json!({ "layout": state.layout }))
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let current: Vec<String> = state.keys.lock().unwrap().iter().cloned().collect();
    let snapshot = serde_json::to_string(&KeyEvent::Snapshot { keys: current }).unwrap();
    if socket.send(Message::Text(snapshot)).await.is_err() {
        return;
    }

    let mut rx = state.tx.subscribe();
    loop {
        match rx.recv().await {
            Ok(json) => {
                if socket.send(Message::Text(json)).await.is_err() {
                    break;
                }
            }
            Err(broadcast::error::RecvError::Closed) => break,
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.list_devices {
        list_all_devices();
        return;
    }

    let devices = open_devices(&args);
    if devices.is_empty() {
        eprintln!(
            "evglow: no input devices found.\n\
             \n\
             Tip — if you use xremap or another key remapper, run:\n\
             \n\
             evglow --list-devices\n\
             \n\
             Then pass the virtual device explicitly:\n\
             \n\
             evglow --device /dev/input/eventN\n\
             \n\
             You may also need: sudo usermod -aG input $USER  (log out and back in)"
        );
        std::process::exit(1);
    }

    let layout = args.layout.clone();
    let (tx, _) = broadcast::channel(BROADCAST_CAPACITY);
    let state = Arc::new(AppState {
        keys: Mutex::new(HashSet::new()),
        tx,
        layout,
    });

    for device in devices {
        spawn_keyboard_reader(device, Arc::clone(&state));
    }

    let app = Router::new()
        .route("/", get(serve_ui))
        .route("/config", get(serve_config))
        .route("/ws", get(ws_handler))
        .with_state(Arc::clone(&state));

    let addr = format!("0.0.0.0:{}", args.port);
    eprintln!("evglow: layout  = {}", state.layout);
    eprintln!("evglow: UI  → http://127.0.0.1:{}", args.port);
    eprintln!("evglow: WS  → ws://127.0.0.1:{}/ws", args.port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
