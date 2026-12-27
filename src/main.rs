/// evglow — broadcast live key-press state from the kernel to the browser.
///
/// Reads keyboard events directly from /dev/input via evdev (no X11/Wayland),
/// maintains a set of currently-held keys, and serves them over WebSocket.
///
/// WebSocket protocol (JSON, port 7331):
///   on connect : {"type":"snapshot","keys":["KEY_A","KEY_LEFTSHIFT",...]}
///   on press   : {"type":"press",   "key":"KEY_A"}
///   on release : {"type":"release", "key":"KEY_A"}
///   on mute    : {"type":"privacy"}          — sensitive window focused
///   on unmute  : {"type":"snapshot","keys":[]} — back to allowed window
///
/// HTTP GET /       → built-in virtual keyboard UI
/// HTTP GET /ws     → WebSocket upgrade endpoint
/// HTTP GET /config → {"layout":"qwertz"} — consumed by the built-in UI
use std::{
    collections::HashSet,
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

use regex::Regex;
use tracing::{error, info, warn};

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
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

const BROADCAST_CAPACITY: usize = 512;

static INDEX_HTML: &str = include_str!("web/index.html");

// ---------------------------------------------------------------------------
// Config file (TOML)
// ---------------------------------------------------------------------------

/// All fields are optional; CLI args take precedence when both are provided.
#[derive(Deserialize, Default)]
struct FileConfig {
    port: Option<u16>,
    layout: Option<String>,
    #[serde(rename = "device-paths", default)]
    device_paths: Vec<String>,
    #[serde(rename = "device-names", default)]
    device_names: Vec<String>,
    class: Option<String>,
    title: Option<String>,
    /// Horizontal offset of the keyboard widget in pixels (OBS overlay mode).
    x: Option<f64>,
    /// Vertical offset of the keyboard widget in pixels (OBS overlay mode).
    y: Option<f64>,
    /// Scale factor applied to the keyboard widget (OBS overlay mode).
    scale: Option<f64>,
    /// Target height in pixels for the keyboard widget (OBS overlay mode).
    /// When set, overrides `scale` by computing scale = height / natural_height.
    height: Option<f64>,
    /// Path to a log file. All log lines are written here in addition to stderr.
    log: Option<String>,
}

fn load_config(path: &str) -> FileConfig {
    let content = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("evglow: cannot read config file {}: {}", path, e);
            return FileConfig::default();
        }
    };
    toml::from_str(&content).unwrap_or_else(|e| {
        eprintln!("evglow: config parse error in {}: {}", path, e);
        FileConfig::default()
    })
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[derive(Parser)]
#[command(
    name = "evglow",
    about = "Broadcast live key-press state from the Linux kernel to the browser"
)]
struct Args {
    /// Path to a TOML config file. CLI flags take precedence over file values.
    #[arg(short, long, value_name = "PATH")]
    config: Option<String>,

    /// Watch this exact /dev/input path (repeatable; skips auto-detection).
    #[arg(long = "device-path", value_name = "PATH")]
    device_path: Vec<String>,

    /// Watch all devices whose name contains NAME (case-insensitive, repeatable).
    /// Example: --device-name xremap
    #[arg(long = "device-name", value_name = "NAME")]
    device_name: Vec<String>,

    /// Print all input devices and exit.
    #[arg(short, long)]
    list_devices: bool,

    /// Port to listen on [default: 7331].
    #[arg(short, long, value_name = "PORT")]
    port: Option<u16>,

    /// Keyboard layout to display in the UI: qwerty, qwertz [default: qwerty].
    #[arg(short = 'L', long, value_name = "LAYOUT")]
    layout: Option<String>,

    /// Only broadcast keys when the focused window class matches PATTERN
    /// (regex, same syntax Hyprland uses for window rules).
    /// Combine with --title for an AND filter. Requires Hyprland.
    #[arg(long = "class", value_name = "PATTERN")]
    class_filter: Option<String>,

    /// Only broadcast keys when the focused window title matches PATTERN
    /// (regex, same syntax Hyprland uses for window rules).
    /// Combine with --class for an AND filter.
    /// Example: --class gamescope --title "Counter-Strike 2"
    /// Requires Hyprland.
    #[arg(long = "title", value_name = "PATTERN")]
    title_filter: Option<String>,

    /// Horizontal pixel offset of the keyboard widget in OBS overlay mode.
    #[arg(long, value_name = "PX")]
    x: Option<f64>,

    /// Vertical pixel offset of the keyboard widget in OBS overlay mode.
    #[arg(long, value_name = "PX")]
    y: Option<f64>,

    /// Scale factor for the keyboard widget in OBS overlay mode [default: 1.0].
    #[arg(long, value_name = "FACTOR")]
    scale: Option<f64>,

    /// Target height in pixels for the keyboard widget in OBS overlay mode.
    /// When set, overrides --scale by computing scale = height / natural_height.
    #[arg(long, value_name = "PX")]
    height: Option<f64>,

    /// Append all log output to this file (in addition to stderr).
    /// Useful when launched via exec-once where stderr is not visible.
    #[arg(long, value_name = "PATH")]
    log: Option<String>,
}

// ---------------------------------------------------------------------------
// Protocol types
// ---------------------------------------------------------------------------

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum KeyEvent {
    Snapshot {
        keys: Vec<String>,
    },
    Press {
        key: String,
    },
    Release {
        key: String,
    },
    /// Sensitive window focused — clients should clear key display.
    Privacy,
}

// ---------------------------------------------------------------------------
// Shared application state
// ---------------------------------------------------------------------------

struct AppState {
    keys: Mutex<HashSet<String>>,
    tx: broadcast::Sender<String>,
    layout: String,
    muted: AtomicBool,
    x: f64,
    y: f64,
    scale: f64,
    height: Option<f64>,
}

// ---------------------------------------------------------------------------
// Device discovery / listing
// ---------------------------------------------------------------------------

fn list_all_devices() {
    println!("{:<28} {:<40} PHYSICAL PATH", "PATH", "NAME");
    println!("{}", "-".repeat(85));
    for (path, device) in evdev::enumerate() {
        let name = device.name().unwrap_or("<unknown>");
        let phys = device.physical_path().unwrap_or("(none)");
        let is_keyboard = device
            .supported_keys()
            .map(|k| k.contains(KeyCode::KEY_A) && k.contains(KeyCode::KEY_SPACE))
            .unwrap_or(false);
        let hint = if is_keyboard { "  ← keyboard" } else { "" };
        println!("{:<28} {:<40} {}{}", path.display(), name, phys, hint);
    }
}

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

fn open_devices(device_paths: &[String], device_names: &[String]) -> Vec<Device> {
    if device_paths.is_empty() && device_names.is_empty() {
        return find_keyboards();
    }

    let mut devices: Vec<Device> = Vec::new();

    for path in device_paths {
        match Device::open(path) {
            Ok(d) => devices.push(d),
            Err(e) => warn!("cannot open {}: {}", path, e),
        }
    }

    for pattern in device_names {
        let needle = pattern.to_lowercase();
        let before = devices.len();
        for (path, device) in evdev::enumerate() {
            if device.name().unwrap_or("").to_lowercase().contains(&needle) {
                info!(
                    "--device-name \"{}\" matched \"{}\" ({})",
                    pattern,
                    device.name().unwrap_or("?"),
                    path.display()
                );
                devices.push(device);
            }
        }
        if devices.len() == before {
            warn!("--device-name \"{}\" matched no devices", pattern);
        }
    }

    devices
}

// ---------------------------------------------------------------------------
// Hyprland focus monitor
// ---------------------------------------------------------------------------

fn hyprland_socket(file: &str) -> Option<String> {
    let runtime = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    Some(format!("{}/hypr/{}/{}", runtime, sig, file))
}

fn query_active_window() -> Option<(String, String)> {
    let path = hyprland_socket(".socket.sock")?;
    let mut stream = UnixStream::connect(&path).ok()?;
    stream.write_all(b"j/activewindow").ok()?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).ok()?;
    let class = json_str_field(&buf, "class")?;
    let title = json_str_field(&buf, "title").unwrap_or_default();
    Some((class, title))
}

fn json_str_field(json: &str, field: &str) -> Option<String> {
    let needle = format!("\"{}\":\"", field);
    let start = json.find(&needle)? + needle.len();
    let end = json[start..].find('"')? + start;
    Some(json[start..end].to_string())
}

fn is_allowed(
    class: &str,
    title: &str,
    class_filter: &Option<Regex>,
    title_filter: &Option<Regex>,
) -> bool {
    let class_ok = class_filter
        .as_ref()
        .map(|r| r.is_match(class))
        .unwrap_or(true);
    let title_ok = title_filter
        .as_ref()
        .map(|r| r.is_match(title))
        .unwrap_or(true);
    class_ok && title_ok
}

fn set_muted(state: &Arc<AppState>, mute: bool) {
    let was_muted = state.muted.swap(mute, Ordering::SeqCst);
    if mute && !was_muted {
        state.keys.lock().unwrap().clear();
        let msg = serde_json::to_string(&KeyEvent::Privacy).unwrap();
        let _ = state.tx.send(msg);
        info!("privacy mode — suppressing key events");
    } else if !mute && was_muted {
        let msg = serde_json::to_string(&KeyEvent::Snapshot { keys: vec![] }).unwrap();
        let _ = state.tx.send(msg);
        info!("active — resuming key events");
    }
}

fn spawn_focus_monitor(
    state: Arc<AppState>,
    class_filter: Option<Regex>,
    title_filter: Option<Regex>,
) {
    if class_filter.is_none() && title_filter.is_none() {
        return;
    }
    thread::spawn(move || {
        if let Some((class, title)) = query_active_window() {
            set_muted(
                &state,
                !is_allowed(&class, &title, &class_filter, &title_filter),
            );
        }
        loop {
            let Some(path) = hyprland_socket(".socket2.sock") else {
                warn!("Hyprland IPC not available — app filtering disabled");
                set_muted(&state, false);
                return;
            };
            match UnixStream::connect(&path) {
                Ok(stream) => {
                    for line in BufReader::new(stream).lines().map_while(Result::ok) {
                        if let Some(("activewindow", data)) = line.split_once(">>") {
                            let (class, title) = data.split_once(',').unwrap_or((data, ""));
                            set_muted(
                                &state,
                                !is_allowed(
                                    class.trim(),
                                    title.trim(),
                                    &class_filter,
                                    &title_filter,
                                ),
                            );
                        }
                    }
                    warn!("Hyprland event socket closed, reconnecting…");
                }
                Err(e) => error!("Hyprland IPC connect error: {e}"),
            }
            thread::sleep(Duration::from_secs(1));
        }
    });
}

// ---------------------------------------------------------------------------
// Per-device blocking reader
// ---------------------------------------------------------------------------

fn spawn_keyboard_reader(mut device: Device, state: Arc<AppState>) {
    let name = device.name().unwrap_or("<unknown>").to_owned();
    thread::spawn(move || {
        info!("watching \"{}\"", name);
        loop {
            let events = match device.fetch_events() {
                Ok(e) => e,
                Err(e) => {
                    error!("read error on \"{}\": {}", name, e);
                    break;
                }
            };
            for ev in events {
                if ev.event_type() != EventType::KEY {
                    continue;
                }
                let value = ev.value();
                if value != 0 && value != 1 {
                    continue;
                }
                if state.muted.load(Ordering::SeqCst) {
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
    Json(serde_json::json!({
        "layout": state.layout,
        "x": state.x,
        "y": state.y,
        "scale": state.scale,
        "height": state.height,
    }))
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    let initial = if state.muted.load(Ordering::SeqCst) {
        serde_json::to_string(&KeyEvent::Privacy).unwrap()
    } else {
        let keys: Vec<String> = state.keys.lock().unwrap().iter().cloned().collect();
        serde_json::to_string(&KeyEvent::Snapshot { keys }).unwrap()
    };
    if socket.send(Message::Text(initial)).await.is_err() {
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
// Tracing initialisation
// ---------------------------------------------------------------------------

/// Initialise tracing. Always logs to stderr; if `log_path` is provided also
/// appends to that file. Returns the worker guard — drop it to flush the file.
fn init_tracing(log_path: Option<&str>) -> Option<tracing_appender::non_blocking::WorkerGuard> {
    use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    match log_path {
        None => {
            tracing_subscriber::registry()
                .with(filter)
                .with(fmt::layer().with_writer(std::io::stderr).with_ansi(false))
                .init();
            None
        }
        Some(path) => {
            let log_path = std::path::Path::new(path);
            let log_dir = log_path.parent().unwrap_or(std::path::Path::new("."));
            let log_file = log_path
                .file_name()
                .unwrap_or(std::ffi::OsStr::new("evglow.log"));
            if let Err(error) = std::fs::create_dir_all(log_dir) {
                eprintln!("evglow: could not create log directory {log_dir:?}: {error}");
            }
            let file_appender = tracing_appender::rolling::never(log_dir, log_file);
            let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
            tracing_subscriber::registry()
                .with(filter)
                .with(fmt::layer().with_writer(std::io::stderr).with_ansi(false))
                .with(fmt::layer().with_writer(non_blocking).with_ansi(false))
                .init();
            Some(guard)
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

    // Load config file, then merge — CLI flags take precedence.
    let file = args.config.as_deref().map(load_config).unwrap_or_default();

    let port = args.port.or(file.port).unwrap_or(7331);
    let layout = args
        .layout
        .or(file.layout)
        .unwrap_or_else(|| "qwerty".into());
    let device_paths = if args.device_path.is_empty() {
        file.device_paths
    } else {
        args.device_path
    };
    let device_names = if args.device_name.is_empty() {
        file.device_names
    } else {
        args.device_name
    };
    let class_pat = args.class_filter.or(file.class);
    let title_pat = args.title_filter.or(file.title);
    let x = args.x.or(file.x).unwrap_or(0.0);
    let y = args.y.or(file.y).unwrap_or(0.0);
    let scale = args.scale.or(file.scale).unwrap_or(1.0);
    let height = args.height.or(file.height);
    let log_path = args.log.or(file.log);

    // Initialise tracing. If a log file is configured, tee output there too.
    let _log_guard = init_tracing(log_path.as_deref());

    let class_filter = class_pat.as_deref().map(|p| {
        Regex::new(p).unwrap_or_else(|e| {
            error!("invalid --class regex \"{}\": {}", p, e);
            std::process::exit(1);
        })
    });
    let title_filter = title_pat.as_deref().map(|p| {
        Regex::new(p).unwrap_or_else(|e| {
            error!("invalid --title regex \"{}\": {}", p, e);
            std::process::exit(1);
        })
    });

    // Print full effective config for troubleshooting.
    info!("config: layout        = {}", layout);
    info!("config: port          = {}", port);
    info!("config: x             = {}", x);
    info!("config: y             = {}", y);
    info!("config: scale         = {}", scale);
    info!(
        "config: height        = {}",
        height.map_or("(unset)".into(), |h| format!("{}px", h))
    );
    info!("config: device-paths  = {:?}", device_paths);
    info!("config: device-names  = {:?}", device_names);
    info!(
        "config: class-filter  = {}",
        class_pat.as_deref().unwrap_or("(unset)")
    );
    info!(
        "config: title-filter  = {}",
        title_pat.as_deref().unwrap_or("(unset)")
    );
    info!(
        "config: log           = {}",
        log_path.as_deref().unwrap_or("(stderr only)")
    );

    let devices = open_devices(&device_paths, &device_names);
    if devices.is_empty() {
        error!(
            "no input devices found — run with --list-devices to see available devices.\n\
             You may also need: sudo usermod -aG input $USER  (log out and back in)"
        );
        std::process::exit(1);
    }

    let (tx, _) = broadcast::channel(BROADCAST_CAPACITY);
    let state = Arc::new(AppState {
        keys: Mutex::new(HashSet::new()),
        tx,
        layout: layout.clone(),
        muted: AtomicBool::new(false),
        x,
        y,
        scale,
        height,
    });

    spawn_focus_monitor(Arc::clone(&state), class_filter, title_filter);

    for device in devices {
        spawn_keyboard_reader(device, Arc::clone(&state));
    }

    info!("UI → http://127.0.0.1:{}", port);
    info!("WS → ws://127.0.0.1:{}/ws", port);

    let app = Router::new()
        .route("/", get(serve_ui))
        .route("/config", get(serve_config))
        .route("/ws", get(ws_handler))
        .with_state(Arc::clone(&state));

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
