//! Umbriel compositor backend using native socket IPC.
//!
//! Umbriel listens on `$UMBRIEL_SOCKET` (or
//! `$XDG_RUNTIME_DIR/umbriel-$WAYLAND_DISPLAY.sock`) and speaks one JSON object
//! per line. A subscription sends the full state of each event family up front
//! and again whenever it changes, so every event replaces the local state.
//!
//! Reference: https://docs.noctalia.dev/umbriel/ipc/

use std::collections::HashMap;
use std::env;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use parking_lot::RwLock;
use serde_json::{Value, json};
use tracing::{debug, trace, warn};

use super::{
    CompositorBackend, KeyboardLayoutCallback, KeyboardLayoutInfo, Window, WindowCallback,
    WindowInfo, WindowListCallback, WindowListSnapshot, WorkspaceCallback, WorkspaceMeta,
    WorkspaceSnapshot,
};

const RECONNECT_INITIAL_MS: u64 = 1000;
const RECONNECT_MAX_MS: u64 = 30000;
const RECONNECT_MULTIPLIER: f64 = 1.5;

const SUBSCRIBE: &[u8] =
    b"{\"cmd\":\"subscribe\",\"events\":[\"workspaces\",\"windows\",\"outputs\",\"keyboard_layout\",\"overview\"]}\n";
/// Idle read timeout, so `stop()` is noticed.
const IDLE_TIMEOUT: Duration = Duration::from_secs(1);
/// One change sends several families within a few milliseconds; wait this
/// long to coalesce related snapshots before emitting.
const SETTLE_TIMEOUT: Duration = Duration::from_millis(5);
/// Emit at least this often while events keep arriving (e.g. during a drag).
const SETTLE_MAX: Duration = Duration::from_millis(50);
const MAX_LINE: usize = 16 * 1024 * 1024;

#[derive(Debug, Default)]
struct OutputData {
    name: String,
    enabled: bool,
    focused: bool,
    active_workspace: String,
}

#[derive(Debug)]
struct WorkspaceData {
    /// Umbriel's `ws-<n>` ID.
    key: String,
    id: i32,
    idx: i32,
    name: String,
    named: bool,
    output: String,
    /// Shown on its output.
    active: bool,
    /// Active on the focused output.
    focused: bool,
    urgent: bool,
    occupied: bool,
    window_count: u32,
    /// Remembered focus, kept while a layer-shell surface has the keyboard.
    focused_window: String,
}

#[derive(Debug)]
struct WindowData {
    key: String,
    id: u64,
    title: String,
    app_id: String,
    /// `ws-<n>` ID, empty for scratchpad windows.
    workspace: String,
    scratchpad: String,
    output: String,
    /// Seat-global activation.
    active: bool,
    urgent: bool,
    minimized: bool,
    minimizable: bool,
    visible: bool,
    floating: bool,
    /// Scrolling-strip position, -1 outside a scrolling layout.
    column: i64,
    row: i64,
    x: i64,
    y: i64,
    tab_index: i64,
}

/// Umbriel's state as reported by the subscription. Everything the panel
/// shows is derived from it on demand, tolerating references between
/// families that are momentarily out of sync.
#[derive(Debug, Default)]
struct UmbrielState {
    outputs: Vec<OutputData>,
    workspaces: Vec<WorkspaceData>,
    windows: Vec<WindowData>,
    keyboard_layout: Option<KeyboardLayoutInfo>,
    overview_open: bool,
    /// The latest payloads, for smart auto-hide. Null while disconnected.
    raw_outputs: Value,
    raw_windows: Value,
}

fn str_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn bool_field(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn int_field(value: &Value, key: &str, default: i64) -> i64 {
    value.get(key).and_then(Value::as_i64).unwrap_or(default)
}

/// Map a `ws-<n>` workspace ID to `n`, or a synthetic ID for other shapes.
fn workspace_id(key: &str) -> i32 {
    key.strip_prefix("ws-")
        .filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|n| n.parse::<i32>().ok())
        .unwrap_or_else(|| super::types::synthetic_id_for_name(key))
}

/// Map an opaque window ID to a u64: its first 16 hex digits when it is hex,
/// otherwise an FNV-1a hash of the whole string.
fn window_id(key: &str) -> u64 {
    if let Some(prefix) = key.get(..16)
        && prefix.bytes().all(|b| b.is_ascii_hexdigit())
        && let Ok(id) = u64::from_str_radix(prefix, 16)
    {
        return id;
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn parse_output(output: &Value) -> Option<OutputData> {
    Some(OutputData {
        name: output.get("name")?.as_str()?.to_string(),
        enabled: bool_field(output, "enabled"),
        focused: bool_field(output, "focused"),
        active_workspace: str_field(output, "active_workspace"),
    })
}

fn parse_workspace(ws: &Value) -> Option<WorkspaceData> {
    let key = ws.get("id")?.as_str()?.to_string();
    // Unattached workspaces have no output (and no index); listing them
    // would put them on every bar.
    let output = ws.get("output")?.as_str().filter(|o| !o.is_empty())?;
    let idx = ws.get("index")?.as_i64()? as i32;
    Some(WorkspaceData {
        id: workspace_id(&key),
        key,
        idx,
        name: ws
            .get("name")
            .and_then(Value::as_str)
            .map_or_else(|| idx.to_string(), String::from),
        named: bool_field(ws, "named"),
        output: output.to_string(),
        active: bool_field(ws, "active"),
        focused: bool_field(ws, "focused"),
        urgent: bool_field(ws, "urgent"),
        occupied: bool_field(ws, "occupied"),
        window_count: int_field(ws, "window_count", 0).max(0) as u32,
        focused_window: str_field(ws, "focused_window"),
    })
}

fn parse_window(window: &Value) -> Option<WindowData> {
    let key = window.get("id")?.as_str().filter(|id| !id.is_empty())?;
    Some(WindowData {
        id: window_id(key),
        key: key.to_string(),
        title: str_field(window, "title"),
        app_id: str_field(window, "app_id"),
        workspace: str_field(window, "workspace"),
        scratchpad: str_field(window, "scratchpad"),
        output: str_field(window, "output"),
        active: bool_field(window, "active"),
        urgent: bool_field(window, "urgent"),
        minimized: bool_field(window, "minimized"),
        minimizable: bool_field(window, "minimizable"),
        visible: bool_field(window, "visible"),
        floating: bool_field(window, "floating"),
        column: int_field(window, "column", -1),
        row: int_field(window, "row", -1),
        x: int_field(window, "x", 0),
        y: int_field(window, "y", 0),
        tab_index: int_field(window, "tab_index", -1),
    })
}

fn parse_all<T>(data: &Value, parse: fn(&Value) -> Option<T>) -> Option<Vec<T>> {
    Some(data.as_array()?.iter().filter_map(parse).collect())
}

impl UmbrielState {
    /// Apply one event line. Returns whether it was a known event.
    fn apply(&mut self, mut event: Value) -> bool {
        if let Some(err) = event.get("err") {
            warn!("Umbriel IPC error: {}", err);
            return false;
        }
        let Some(data) = event.get_mut("data").map(Value::take) else {
            return false;
        };
        match event.get("event").and_then(Value::as_str) {
            Some("outputs") => {
                let Some(outputs) = parse_all(&data, parse_output) else {
                    return false;
                };
                self.outputs = outputs;
                self.raw_outputs = data;
            }
            Some("workspaces") => {
                let Some(workspaces) = parse_all(&data, parse_workspace) else {
                    return false;
                };
                self.workspaces = workspaces;
            }
            Some("windows") => {
                let Some(windows) = parse_all(&data, parse_window) else {
                    return false;
                };
                self.windows = windows;
                self.raw_windows = data;
            }
            Some("keyboard_layout") => {
                let Some(names) = data.get("names").and_then(Value::as_array) else {
                    return false;
                };
                let Some(name) = data
                    .get("current_index")
                    .and_then(Value::as_u64)
                    .and_then(|i| usize::try_from(i).ok())
                    .and_then(|i| names.get(i))
                    .and_then(Value::as_str)
                else {
                    return false;
                };
                self.keyboard_layout = Some(KeyboardLayoutInfo {
                    layout_name: name.to_owned(),
                    layout_count: Some(names.len()),
                });
            }
            Some("overview") => self.overview_open = bool_field(&data, "open"),
            _ => return false,
        }
        true
    }

    fn disconnected(&mut self) {
        // Keep widget state until resubscription, but never hide the bar using stale geometry.
        self.raw_outputs = Value::Null;
        self.raw_windows = Value::Null;
    }

    fn scene(&self) -> Option<super::visibility::Snapshot> {
        super::visibility::umbriel_scene(&self.raw_outputs, &self.raw_windows, self.overview_open)
    }

    fn workspace(&self, key: &str) -> Option<&WorkspaceData> {
        self.workspaces.iter().find(|ws| ws.key == key)
    }

    fn window(&self, key: &str) -> Option<&WindowData> {
        self.windows.iter().find(|win| win.key == key)
    }

    /// Enabled outputs, or the outputs named by workspaces until the outputs
    /// snapshot arrives.
    fn output_names(&self) -> Vec<String> {
        if self.outputs.is_empty() {
            let mut names: Vec<String> =
                self.workspaces.iter().map(|ws| ws.output.clone()).collect();
            names.sort();
            names.dedup();
            names
        } else {
            self.outputs
                .iter()
                .filter(|o| o.enabled)
                .map(|o| o.name.clone())
                .collect()
        }
    }

    fn focused_output(&self) -> Option<&str> {
        self.outputs
            .iter()
            .find(|o| o.focused)
            .map(|o| o.name.as_str())
            .or_else(|| {
                self.workspaces
                    .iter()
                    .find(|ws| ws.focused)
                    .map(|ws| ws.output.as_str())
            })
    }

    /// The workspace shown on `output`.
    fn active_workspace_on(&self, output: &str) -> Option<&WorkspaceData> {
        self.workspaces
            .iter()
            .find(|ws| ws.active && ws.output == output)
            .or_else(|| {
                let key = &self
                    .outputs
                    .iter()
                    .find(|o| o.name == output)?
                    .active_workspace;
                self.workspace(key)
            })
    }

    /// Workspaces ordered by output, then index.
    fn workspace_list(&self) -> Vec<WorkspaceMeta> {
        let mut workspaces: Vec<&WorkspaceData> = self.workspaces.iter().collect();
        workspaces.sort_by_key(|ws| (&ws.output, ws.idx, ws.id));
        workspaces
            .into_iter()
            .map(|ws| WorkspaceMeta {
                id: ws.id,
                idx: ws.idx,
                name: ws.name.clone(),
                output: Some(ws.output.clone()),
            })
            .collect()
    }

    fn snapshot(&self) -> WorkspaceSnapshot {
        let mut snapshot = WorkspaceSnapshot::default();
        for output in self.output_names() {
            snapshot.per_output.entry(output).or_default();
        }
        for ws in &self.workspaces {
            let per_out = snapshot.per_output.entry(ws.output.clone()).or_default();
            // Counts for every workspace, so `show_unoccupied` can list empty ones.
            snapshot.window_counts.insert(ws.id, ws.window_count);
            per_out.window_counts.insert(ws.id, ws.window_count);
            if ws.occupied {
                snapshot.occupied_workspaces.insert(ws.id);
                per_out.occupied_workspaces.insert(ws.id);
            }
            if ws.active {
                per_out.active_workspace.insert(ws.id);
            }
            if ws.focused {
                snapshot.active_workspace.insert(ws.id);
            }
            if ws.urgent {
                snapshot.urgent_workspaces.insert(ws.id);
            }
        }
        snapshot
    }

    fn remembered_window(&self, output: &str) -> Option<&WindowData> {
        let ws = self.active_workspace_on(output)?;
        self.window(&ws.focused_window)
            .filter(|win| win.visible && win.output == output)
    }

    /// Umbriel's focused output follows the pointer, which can be on a
    /// different monitor from the window receiving keyboard input.
    fn keyboard_focus(&self) -> Option<&WindowData> {
        self.windows.iter().find(|win| win.active)
    }

    fn per_output_windows(&self) -> HashMap<String, WindowInfo> {
        let focus = self.keyboard_focus();
        self.output_names()
            .into_iter()
            .map(|output| {
                let active = focus.filter(|win| win.output == output);
                let window = active.or_else(|| self.remembered_window(&output));
                let info = WindowInfo {
                    title: window.map(|win| win.title.clone()).unwrap_or_default(),
                    app_id: window.map(|win| win.app_id.clone()).unwrap_or_default(),
                    focused: active.is_some(),
                    output: Some(output.clone()),
                };
                (output, info)
            })
            .collect()
    }

    fn focused_window(&self) -> Option<WindowInfo> {
        let window = self.keyboard_focus()?;
        Some(WindowInfo {
            title: window.title.clone(),
            app_id: window.app_id.clone(),
            focused: true,
            output: Some(window.output.clone()),
        })
    }

    fn window_list(&self) -> Vec<Window> {
        let mut entries: Vec<(_, Window)> = Vec::new();
        for win in &self.windows {
            let is_scratchpad = win.workspace.is_empty() && !win.scratchpad.is_empty();
            // Shown scratchpad windows belong to the workspace they cover.
            let workspace = if is_scratchpad {
                if !win.visible {
                    continue;
                }
                self.active_workspace_on(&win.output)
            } else {
                self.workspace(&win.workspace)
            };
            let workspace_id = if is_scratchpad {
                workspace.map(|ws| ws.id)
            } else {
                (!win.workspace.is_empty()).then(|| workspace_id(&win.workspace))
            };
            // Floating windows sort by ID only, so dragging one doesn't
            // reshuffle the taskbar.
            let position = if win.floating {
                (0, 0, 0)
            } else if win.column >= 0 {
                (win.column, win.row, win.tab_index)
            } else {
                (win.x, win.y, win.tab_index)
            };
            let key = (
                win.output.clone(),
                workspace.map_or(i32::MAX, |ws| ws.idx),
                win.floating,
                position,
                win.key.clone(),
            );
            entries.push((
                key,
                Window {
                    id: win.id,
                    title: win.title.clone(),
                    app_id: win.app_id.clone(),
                    workspace_id,
                    output: (!win.output.is_empty()).then(|| win.output.clone()),
                    is_focused: win.active,
                    is_urgent: win.urgent,
                    is_scratchpad,
                    is_minimized: win.minimized,
                    ..Default::default()
                },
            ));
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        entries.into_iter().map(|(_, win)| win).collect()
    }

    fn window_request(&self, window_id: u64, allow_minimize: bool) -> Option<Value> {
        let win = self.windows.iter().find(|win| win.id == window_id)?;
        let action = if allow_minimize && win.active && win.minimizable && !win.minimized {
            "window-minimize"
        } else {
            // Focusing a minimized window also restores it.
            "window-focus"
        };
        Some(json!({"cmd": "action", "action": action, "window": win.key}))
    }

    fn switch_request(&self, workspace_id: i32) -> Option<Value> {
        let ws = self.workspaces.iter().find(|ws| ws.id == workspace_id)?;
        Some(if ws.named {
            json!({"cmd": "action", "action": "workspace-switch", "workspace": ws.name})
        } else {
            json!({
                "cmd": "action", "action": "workspace-switch",
                "workspace": ws.idx, "output": ws.output,
            })
        })
    }
}

/// What was last sent to the callbacks. Umbriel re-sends whole families for
/// changes the panel doesn't show, so only changed values are emitted.
#[derive(Default)]
struct Emitted {
    workspaces: Option<(Vec<WorkspaceMeta>, WorkspaceSnapshot)>,
    windows: HashMap<String, WindowInfo>,
    window_list: Option<Vec<Window>>,
    keyboard_layout: Option<KeyboardLayoutInfo>,
}

#[derive(Default)]
struct Updates {
    snapshot: Option<WorkspaceSnapshot>,
    windows: Vec<WindowInfo>,
    window_list: Option<Vec<Window>>,
    keyboard_layout: Option<KeyboardLayoutInfo>,
}

impl Emitted {
    fn update(&mut self, state: &UmbrielState) -> Updates {
        let mut updates = Updates::default();

        // Renames and re-indexing change the metadata alone.
        let workspaces = (state.workspace_list(), state.snapshot());
        let workspaces_changed = self.workspaces.as_ref() != Some(&workspaces);
        if workspaces_changed {
            updates.snapshot = Some(workspaces.1.clone());
            self.workspaces = Some(workspaces);
        }

        let per_output = state.per_output_windows();
        // Global title widgets ignore unfocused outputs. An unscoped clear
        // resets the manager's cache too, so replay all local titles after it.
        if self.windows.values().any(|w| w.focused) && !per_output.values().any(|w| w.focused) {
            updates.windows.push(WindowInfo::default());
            self.windows.clear();
        }
        updates.windows.extend(
            per_output
                .iter()
                .filter(|(output, info)| self.windows.get(*output) != Some(info))
                .map(|(_, info)| info.clone()),
        );
        // The focused output last, so it ends up marked focused.
        updates.windows.sort_by_key(|info| info.focused);
        self.windows = per_output;

        // Separator labels resolve workspace metadata, so resend on its changes.
        let window_list = state.window_list();
        if workspaces_changed || self.window_list.as_ref() != Some(&window_list) {
            updates.window_list = Some(window_list.clone());
            self.window_list = Some(window_list);
        }

        if state.keyboard_layout.is_some() && state.keyboard_layout != self.keyboard_layout {
            updates.keyboard_layout = state.keyboard_layout.clone();
            self.keyboard_layout = state.keyboard_layout.clone();
        }

        updates
    }
}

struct Callbacks {
    workspace: WorkspaceCallback,
    window: WindowCallback,
    keyboard_layout: Option<KeyboardLayoutCallback>,
    window_list: Option<WindowListCallback>,
}

pub struct UmbrielBackend {
    running: Arc<AtomicBool>,
    event_thread: Mutex<Option<JoinHandle<()>>>,
    socket_path: RwLock<Option<String>>,
    state: Arc<RwLock<UmbrielState>>,
    keyboard_layout_callback: Mutex<Option<KeyboardLayoutCallback>>,
    window_list_callback: Mutex<Option<WindowListCallback>>,
}

fn socket_path() -> Option<String> {
    if let Ok(path) = env::var("UMBRIEL_SOCKET")
        && !path.is_empty()
    {
        return Some(path);
    }
    let runtime = env::var("XDG_RUNTIME_DIR").ok()?;
    let display = env::var("WAYLAND_DISPLAY").ok()?;
    Some(format!("{runtime}/umbriel-{display}.sock"))
}

fn is_timeout(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
}

/// Sleep for `duration`, waking early when the backend stops.
fn sleep_while_running(running: &AtomicBool, duration: Duration) {
    let deadline = Instant::now() + duration;
    while running.load(Ordering::SeqCst) {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        thread::sleep(left.min(Duration::from_millis(100)));
    }
}

impl UmbrielBackend {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            event_thread: Mutex::new(None),
            socket_path: RwLock::new(None),
            state: Arc::new(RwLock::new(UmbrielState::default())),
            keyboard_layout_callback: Mutex::new(None),
            window_list_callback: Mutex::new(None),
        }
    }

    fn send_window_request(&self, window_id: u64, allow_minimize: bool) {
        let Some(request) = self.state.read().window_request(window_id, allow_minimize) else {
            debug!("Unknown Umbriel window {}", window_id);
            return;
        };
        self.send_request(&request);
    }

    /// Send one request on a fresh connection and read the one-line reply.
    fn send_request(&self, request: &Value) {
        let Some(path) = self.socket_path.read().clone() else {
            warn!("Umbriel socket path unknown");
            return;
        };
        let result = (|| -> std::io::Result<String> {
            let mut stream = UnixStream::connect(path)?;
            stream.set_read_timeout(Some(Duration::from_secs(2)))?;
            stream.set_write_timeout(Some(Duration::from_secs(2)))?;
            stream.write_all(format!("{request}\n").as_bytes())?;
            let mut reply = String::new();
            BufReader::new(stream).read_line(&mut reply)?;
            Ok(reply)
        })();
        match result {
            Ok(reply) => match serde_json::from_str::<Value>(&reply) {
                Ok(reply) if reply.get("err").is_some() => {
                    warn!("Umbriel rejected {}: {}", request, reply["err"]);
                }
                Ok(_) => {}
                Err(e) => debug!("Unreadable Umbriel reply to {}: {}", request, e),
            },
            Err(e) => warn!("Umbriel request {} failed: {}", request, e),
        }
    }

    /// Send what changed since the last emission. The lock is released
    /// before any callback runs.
    fn emit(state: &RwLock<UmbrielState>, callbacks: &Callbacks, emitted: &mut Emitted) {
        let updates = emitted.update(&state.read());

        if let Some(snapshot) = updates.snapshot {
            (callbacks.workspace)(snapshot);
        }
        for info in updates.windows {
            (callbacks.window)(info);
        }
        if let Some(wl_cb) = &callbacks.window_list
            && let Some(windows) = updates.window_list
        {
            wl_cb(WindowListSnapshot { windows });
        }
        if let Some(kb_cb) = &callbacks.keyboard_layout
            && let Some(info) = updates.keyboard_layout
        {
            kb_cb(info);
        }
    }

    /// Apply every complete line in `buffer`, keeping a trailing partial one.
    /// Returns whether any line was a known event.
    fn apply_lines(buffer: &mut Vec<u8>, state: &RwLock<UmbrielState>) -> bool {
        let Some(end) = buffer.iter().rposition(|b| *b == b'\n') else {
            return false;
        };
        let mut applied = false;
        {
            let mut state = state.write();
            for line in buffer[..end].split(|b| *b == b'\n') {
                if line.iter().all(u8::is_ascii_whitespace) {
                    continue;
                }
                match serde_json::from_slice::<Value>(line) {
                    Ok(event) => applied |= state.apply(event),
                    Err(e) => trace!("Failed to parse Umbriel event: {}", e),
                }
            }
        }
        buffer.drain(..=end);
        applied
    }

    /// Read one subscription until it ends or the backend stops.
    fn read_events(
        running: &AtomicBool,
        stream: &mut UnixStream,
        state: &RwLock<UmbrielState>,
        callbacks: &Callbacks,
        emitted: &mut Emitted,
        backoff_ms: &mut u64,
    ) -> std::io::Result<()> {
        stream.write_all(SUBSCRIBE)?;
        stream.set_read_timeout(Some(IDLE_TIMEOUT))?;

        // Lines can be long; a timeout mid-line keeps what was read so far.
        let mut buffer = Vec::new();
        let mut chunk = vec![0u8; 64 * 1024];
        let mut pending_since: Option<Instant> = None;

        while running.load(Ordering::SeqCst) {
            match stream.read(&mut chunk) {
                Ok(0) => return Ok(()),
                Ok(n) => {
                    buffer.extend_from_slice(&chunk[..n]);
                    if Self::apply_lines(&mut buffer, state) {
                        *backoff_ms = RECONNECT_INITIAL_MS;
                        if pending_since.is_none() {
                            pending_since = Some(Instant::now());
                            stream.set_read_timeout(Some(SETTLE_TIMEOUT))?;
                        }
                    }
                    if buffer.len() > MAX_LINE {
                        return Err(std::io::Error::new(
                            ErrorKind::InvalidData,
                            "oversized event line",
                        ));
                    }
                    if pending_since.is_none_or(|since| since.elapsed() < SETTLE_MAX) {
                        continue;
                    }
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) if is_timeout(&e) => {
                    if pending_since.is_none() {
                        continue;
                    }
                }
                Err(e) => return Err(e),
            }
            pending_since = None;
            stream.set_read_timeout(Some(IDLE_TIMEOUT))?;
            super::visibility::notify_changed();
            Self::emit(state, callbacks, emitted);
        }
        Ok(())
    }

    /// Run the event loop (in background thread). Every subscription starts
    /// with the full state, so a reconnect resynchronizes it.
    fn event_loop(
        running: Arc<AtomicBool>,
        state: Arc<RwLock<UmbrielState>>,
        socket_path: String,
        callbacks: Callbacks,
    ) {
        let mut backoff_ms = RECONNECT_INITIAL_MS;
        let mut emitted = Emitted::default();

        while running.load(Ordering::SeqCst) {
            let result = UnixStream::connect(&socket_path).and_then(|mut stream| {
                Self::read_events(
                    &running,
                    &mut stream,
                    &state,
                    &callbacks,
                    &mut emitted,
                    &mut backoff_ms,
                )
            });
            state.write().disconnected();
            super::visibility::notify_changed();
            if !running.load(Ordering::SeqCst) {
                break;
            }
            match result {
                Ok(()) => warn!(
                    "Umbriel closed the event stream. Reconnecting in {}ms",
                    backoff_ms
                ),
                Err(e) => warn!(
                    "Umbriel event stream failed: {}. Reconnecting in {}ms",
                    e, backoff_ms
                ),
            }
            // An accepted connection can still be closed right away (e.g. a
            // rejected subscription), so back off after every disconnect.
            sleep_while_running(&running, Duration::from_millis(backoff_ms));
            backoff_ms =
                ((backoff_ms as f64) * RECONNECT_MULTIPLIER).min(RECONNECT_MAX_MS as f64) as u64;
        }

        debug!("Umbriel event loop exiting");
    }
}

impl CompositorBackend for UmbrielBackend {
    fn visibility_reader(&self) -> Option<super::visibility::VisibilityReader> {
        if !self.running.load(Ordering::SeqCst) {
            return None;
        }
        let state = Arc::clone(&self.state);
        Some(super::visibility::VisibilityReader::Umbriel(Arc::new(
            move || state.read().scene(),
        )))
    }

    fn start(&self, on_workspace_update: WorkspaceCallback, on_window_update: WindowCallback) {
        if self.running.swap(true, Ordering::SeqCst) {
            warn!("UmbrielBackend already running");
            return;
        }

        debug!("Starting UmbrielBackend");

        let Some(socket_path) = socket_path() else {
            warn!("Neither UMBRIEL_SOCKET nor XDG_RUNTIME_DIR and WAYLAND_DISPLAY are set");
            self.running.store(false, Ordering::SeqCst);
            return;
        };
        *self.socket_path.write() = Some(socket_path.clone());

        let running = Arc::clone(&self.running);
        let state = Arc::clone(&self.state);
        let callbacks = Callbacks {
            workspace: on_workspace_update,
            window: on_window_update,
            keyboard_layout: self
                .keyboard_layout_callback
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
            window_list: self
                .window_list_callback
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
        };

        let handle = match thread::Builder::new()
            .name("umbriel-event-loop".into())
            .spawn(move || Self::event_loop(running, state, socket_path, callbacks))
        {
            Ok(handle) => handle,
            Err(err) => {
                self.running.store(false, Ordering::SeqCst);
                warn!("Failed to start Umbriel event loop: {err}");
                return;
            }
        };

        *self.event_thread.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle);

        debug!("UmbrielBackend started");
    }

    fn stop(&self) {
        if !self.running.swap(false, Ordering::SeqCst) {
            return;
        }

        debug!("Stopping UmbrielBackend");

        if let Some(handle) = self
            .event_thread
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            let _ = handle.join();
        }

        debug!("UmbrielBackend stopped");
    }

    fn list_workspaces(&self) -> Vec<WorkspaceMeta> {
        self.state.read().workspace_list()
    }

    fn get_workspace_snapshot(&self) -> WorkspaceSnapshot {
        self.state.read().snapshot()
    }

    fn get_focused_window(&self) -> Option<WindowInfo> {
        self.state.read().focused_window()
    }

    fn get_focused_output(&self) -> Option<String> {
        self.state.read().focused_output().map(str::to_owned)
    }

    fn switch_workspace(&self, workspace_id: i32) {
        // Umbriel can't switch by ID: named workspaces go by name, others by
        // index on their output.
        let Some(request) = self.state.read().switch_request(workspace_id) else {
            debug!("Unknown Umbriel workspace {}", workspace_id);
            return;
        };
        self.send_request(&request);
    }

    fn quit_compositor(&self) {
        debug!("Sending quit request to Umbriel");
        self.send_request(&json!({
            "cmd": "action", "action": "session-quit", "skip_confirmation": true,
        }));
    }

    fn name(&self) -> &'static str {
        "Umbriel"
    }

    fn set_keyboard_layout_callback(&self, callback: KeyboardLayoutCallback) {
        *self
            .keyboard_layout_callback
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(callback);
    }

    fn get_keyboard_layout(&self) -> Option<KeyboardLayoutInfo> {
        self.state.read().keyboard_layout.clone()
    }

    fn switch_keyboard_layout_next(&self) {
        self.send_request(&json!({"cmd": "action", "action": "keyboard-layout-next"}));
    }

    fn list_windows(&self) -> Vec<Window> {
        self.state.read().window_list()
    }

    fn provides_window_list(&self) -> bool {
        true
    }

    fn set_window_list_callback(&self, callback: WindowListCallback) {
        *self
            .window_list_callback
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(callback);
    }

    fn focus_window(&self, window_id: u64) {
        self.send_window_request(window_id, false);
    }

    fn activate_or_minimize(&self, window_id: u64) {
        self.send_window_request(window_id, true);
    }
}

impl Drop for UmbrielBackend {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::atomic::AtomicUsize;

    use super::*;

    fn event(family: &str, data: Value) -> Value {
        json!({"event": family, "data": data})
    }

    fn with(mut base: Value, overrides: Value) -> Value {
        if let (Some(base), Some(overrides)) = (base.as_object_mut(), overrides.as_object()) {
            base.extend(overrides.clone());
        }
        base
    }

    fn output(name: &str, x: i64, focused: bool, workspace: &str) -> Value {
        json!({
            "name": name, "enabled": true, "focused": focused, "active_workspace": workspace,
            "position": {"x": x, "y": 0}, "logical_size": {"width": 1000, "height": 800},
        })
    }

    fn workspace(n: i32, output: &str, index: i32, count: u32, overrides: Value) -> Value {
        with(
            json!({
                "id": format!("ws-{n}"), "index": index, "name": index.to_string(),
                "named": false, "output": output, "active": false, "focused": false,
                "urgent": false, "occupied": count > 0, "window_count": count,
                "focused_window": "",
            }),
            overrides,
        )
    }

    /// A tiled window in a scrolling layout; `n` becomes a hex ID.
    fn window(n: u64, workspace: &str, output: &str, overrides: Value) -> Value {
        with(
            json!({
                "id": format!("{n:016x}{:016x}", 0), "title": format!("w{n}"),
                "app_id": format!("app{n}"), "workspace": workspace, "scratchpad": "",
                "output": output, "active": false, "focused": false, "urgent": false,
                "minimized": false, "visible": true, "floating": false, "fullscreen": false,
                "column": -1, "row": -1, "tab_index": -1, "x": 0, "y": 0, "w": 100, "h": 100,
            }),
            overrides,
        )
    }

    fn key(n: u64) -> String {
        format!("{n:016x}{:016x}", 0)
    }

    /// DP-1 (focused) shows ws-1 with windows 1-3 (2 active) and hides empty
    /// ws-2; DP-2 shows ws-3 with window 4.
    fn setup() -> UmbrielState {
        let mut state = UmbrielState::default();
        state.apply(event(
            "outputs",
            json!([
                output("DP-1", 0, true, "ws-1"),
                output("DP-2", 1000, false, "ws-3")
            ]),
        ));
        state.apply(event(
            "workspaces",
            json!([
                workspace(
                    1,
                    "DP-1",
                    1,
                    3,
                    json!({"active": true, "focused": true, "focused_window": key(2)})
                ),
                workspace(2, "DP-1", 2, 0, json!({})),
                workspace(
                    3,
                    "DP-2",
                    1,
                    1,
                    json!({"active": true, "focused_window": key(4)})
                ),
            ]),
        ));
        state.apply(event(
            "windows",
            json!([
                window(3, "ws-1", "DP-1", json!({"column": 1, "row": 0})),
                window(
                    2,
                    "ws-1",
                    "DP-1",
                    json!({"column": 0, "row": 1, "active": true, "focused": true})
                ),
                window(1, "ws-1", "DP-1", json!({"column": 0, "row": 0})),
                window(4, "ws-3", "DP-2", json!({"focused": true})),
            ]),
        ));
        state
    }

    fn set<const N: usize>(ids: [i32; N]) -> HashSet<i32> {
        ids.into_iter().collect()
    }

    fn titles(state: &UmbrielState) -> Vec<(String, String, bool)> {
        let mut titles: Vec<_> = state
            .per_output_windows()
            .into_values()
            .map(|info| (info.output.unwrap_or_default(), info.title, info.focused))
            .collect();
        titles.sort();
        titles
    }

    fn t(output: &str, title: &str, focused: bool) -> (String, String, bool) {
        (output.to_string(), title.to_string(), focused)
    }

    fn window_ids(state: &UmbrielState) -> Vec<u64> {
        state.window_list().iter().map(|win| win.id).collect()
    }

    #[test]
    fn ids_parse_with_fallbacks() {
        assert_eq!(workspace_id("ws-12"), 12);
        for odd in ["ws-", "ws-x", "ws--1", "12", "web"] {
            assert_eq!(
                workspace_id(odd),
                super::super::types::synthetic_id_for_name(odd)
            );
        }
        assert_eq!(
            window_id("b4c931a9ee79232bb09981ce6134f045"),
            0xb4c9_31a9_ee79_232b
        );
        // Too short or not hex: hashed, and stable.
        assert_eq!(window_id("abc"), window_id("abc"));
        assert_ne!(window_id("abc"), window_id("abd"));
        assert_ne!(window_id("zzzzzzzzzzzzzzzzzz"), 0);
    }

    #[test]
    fn snapshot_reports_real_occupancy_and_every_count() {
        let mut state = setup();
        // The unattached workspace (no output) is skipped.
        state.apply(event(
            "workspaces",
            json!([
                workspace(
                    1,
                    "DP-1",
                    1,
                    3,
                    json!({"active": true, "focused": true, "urgent": true})
                ),
                workspace(2, "DP-1", 2, 0, json!({})),
                workspace(3, "DP-2", 1, 1, json!({"active": true})),
                workspace(
                    9,
                    "DP-1",
                    0,
                    2,
                    json!({"output": null, "index": null, "named": true, "name": "mail"})
                ),
            ]),
        ));
        assert_eq!(state.workspace_list().len(), 3);

        let snapshot = state.snapshot();
        assert_eq!(snapshot.active_workspace, set([1]));
        assert_eq!(snapshot.occupied_workspaces, set([1, 3]));
        assert_eq!(snapshot.urgent_workspaces, set([1]));
        assert_eq!(
            snapshot.window_counts,
            HashMap::from([(1, 3), (2, 0), (3, 1)])
        );

        let dp1 = &snapshot.per_output["DP-1"];
        assert_eq!(dp1.active_workspace, set([1]));
        assert_eq!(dp1.occupied_workspaces, set([1]));
        assert_eq!(dp1.window_counts, HashMap::from([(1, 3), (2, 0)]));
        let dp2 = &snapshot.per_output["DP-2"];
        assert_eq!(dp2.active_workspace, set([3]));
        assert_eq!(dp2.window_counts, HashMap::from([(3, 1)]));

        let names: Vec<_> = state
            .workspace_list()
            .into_iter()
            .map(|ws| (ws.id, ws.idx, ws.output.unwrap_or_default()))
            .collect();
        assert_eq!(
            names,
            vec![
                (1, 1, "DP-1".into()),
                (2, 2, "DP-1".into()),
                (3, 1, "DP-2".into())
            ]
        );
    }

    #[test]
    fn titles_follow_the_active_window_and_remembered_focus() {
        let mut state = setup();
        assert_eq!(
            titles(&state),
            vec![t("DP-1", "w2", true), t("DP-2", "w4", false)]
        );
        assert_eq!(
            state.focused_window().map(|info| info.title),
            Some("w2".into())
        );

        // A popover takes the keyboard. Only per-output titles remain.
        let mut windows = state.raw_windows.clone();
        windows[1]["active"] = json!(false);
        state.apply(event("windows", windows));
        assert_eq!(
            titles(&state),
            vec![t("DP-1", "w2", false), t("DP-2", "w4", false)]
        );
        assert_eq!(state.focused_window(), None);
        assert!(!state.window_list().iter().any(|w| w.is_focused));

        // Switching DP-1 to the empty workspace clears its title only.
        state.apply(event(
            "workspaces",
            json!([
                workspace(1, "DP-1", 1, 3, json!({"focused_window": key(2)})),
                workspace(2, "DP-1", 2, 0, json!({"active": true, "focused": true})),
                workspace(
                    3,
                    "DP-2",
                    1,
                    1,
                    json!({"active": true, "focused_window": key(4)})
                ),
            ]),
        ));
        state.windows[1].visible = false;
        assert_eq!(
            titles(&state),
            vec![t("DP-1", "", false), t("DP-2", "w4", false)]
        );
        assert_eq!(state.focused_window(), None);
        assert_eq!(state.focused_output(), Some("DP-1"));
    }

    #[test]
    fn pointer_motion_does_not_change_keyboard_focus_or_restore_it_after_loss() {
        let mut state = setup();
        let mut emitted = Emitted::default();
        emitted.update(&state);
        state.outputs[0].focused = false;
        state.outputs[1].focused = true;
        state.workspaces[0].focused = false;
        state.workspaces[2].focused = true;

        assert_eq!(state.focused_output(), Some("DP-2"));
        assert_eq!(state.focused_window().unwrap().title, "w2");
        assert!(emitted.update(&state).windows.is_empty());
        assert!(
            state
                .window_list()
                .iter()
                .any(|w| w.is_focused && w.id == 2)
        );

        let mut windows = state.raw_windows.clone();
        windows[1]["active"] = json!(false);
        state.apply(event("windows", windows));
        let updates = emitted.update(&state);
        assert_eq!(updates.windows[0], WindowInfo::default());
        assert_eq!(updates.windows.len(), 3);
        let local = state.per_output_windows();
        for info in &updates.windows[1..] {
            assert!(!info.focused);
            assert_eq!(local.get(info.output.as_ref().unwrap()), Some(info));
        }
        assert!(!updates.window_list.unwrap().iter().any(|w| w.is_focused));
        assert!(emitted.update(&state).windows.is_empty());

        state.windows[1].active = true;
        let updates = emitted.update(&state);
        assert_eq!(updates.windows, vec![state.focused_window().unwrap()]);
    }

    #[test]
    fn hidden_remembered_window_has_no_local_title() {
        let mut state = setup();
        state.windows[3].visible = false;
        assert_eq!(titles(&state)[1], t("DP-2", "", false));
    }

    #[test]
    fn taskbar_minimizes_only_an_active_eligible_window() {
        let mut state = setup();
        let focus = json!({"cmd": "action", "action": "window-focus", "window": key(2)});
        let minimize = json!({"cmd": "action", "action": "window-minimize", "window": key(2)});
        let floating = json!({"floating": true, "active": true, "minimizable": true});
        for (fields, expected) in [
            (floating.clone(), &minimize),
            (json!({"active": true, "minimizable": false}), &focus),
            (
                with(
                    floating.clone(),
                    json!({"pinned": true, "minimizable": false}),
                ),
                &focus,
            ),
            (with(floating.clone(), json!({"active": false})), &focus),
            (with(floating, json!({"minimized": true})), &focus),
        ] {
            state.apply(event("windows", json!([window(2, "ws-1", "DP-1", fields)])));
            assert_eq!(state.window_request(2, true).as_ref(), Some(expected));
            // Workspace icons always focus, including an already active window.
            assert_eq!(state.window_request(2, false).as_ref(), Some(&focus));
        }
        assert_eq!(state.window_request(99, true), None);
    }

    #[test]
    fn floating_taskbar_order_survives_focus_promotion() {
        let mut state = setup();
        for (active, other) in [(5, 6), (6, 5)] {
            state.apply(event(
                "windows",
                json!([
                    window(
                        active,
                        "ws-1",
                        "DP-1",
                        json!({"floating": true, "active": true})
                    ),
                    window(other, "ws-1", "DP-1", json!({"floating": true})),
                ]),
            ));
            assert_eq!(window_ids(&state), vec![5, 6]);
        }
    }

    #[test]
    fn window_list_orders_tiled_by_layout_and_floating_last_by_id() {
        let mut state = setup();
        assert_eq!(window_ids(&state), vec![1, 2, 3, 4]);

        // Outside a scrolling layout tiled windows go by position; floating
        // windows follow by ID, wherever they are dragged.
        let windows = |float_x: i64| {
            json!([
                window(5, "ws-1", "DP-1", json!({"floating": true, "x": float_x})),
                window(1, "ws-1", "DP-1", json!({"x": 500, "y": 0})),
                window(2, "ws-1", "DP-1", json!({"x": 0, "y": 400})),
                window(3, "ws-1", "DP-1", json!({"x": 0, "y": 0})),
                window(6, "ws-1", "DP-1", json!({"floating": true, "x": 10})),
            ])
        };
        state.apply(event("windows", windows(900)));
        assert_eq!(window_ids(&state), vec![3, 2, 1, 5, 6]);
        state.apply(event("windows", windows(-50)));
        assert_eq!(window_ids(&state), vec![3, 2, 1, 5, 6]);
    }

    #[test]
    fn scratchpad_and_minimized_windows() {
        let mut state = setup();
        let scratch = |visible: bool| {
            window(
                7,
                "",
                "DP-2",
                json!({"scratchpad": "default", "floating": true, "visible": visible}),
            )
        };
        let mut windows = state.raw_windows.clone();
        windows.as_array_mut().unwrap().push(scratch(false));
        windows[0]["minimized"] = json!(true);
        windows[0]["visible"] = json!(false);
        state.apply(event("windows", windows.clone()));
        assert_eq!(window_ids(&state), vec![1, 2, 3, 4]);
        let list = state.window_list();
        assert!(list.iter().find(|w| w.id == 3).unwrap().is_minimized);

        windows[4] = scratch(true);
        state.apply(event("windows", windows));
        let list = state.window_list();
        let shown = list.iter().find(|w| w.id == 7).unwrap();
        assert!(shown.is_scratchpad);
        assert_eq!(shown.workspace_id, Some(3));
        assert_eq!(shown.output.as_deref(), Some("DP-2"));
    }

    #[test]
    fn dangling_references_are_tolerated() {
        let mut state = setup();
        let mut windows = state.raw_windows.clone();
        windows
            .as_array_mut()
            .unwrap()
            .push(window(8, "ws-42", "DP-3", json!({"active": true})));
        windows[1]["active"] = json!(false);
        state.apply(event("windows", windows));
        // The workspaces and outputs snapshots haven't caught up yet.
        let list = state.window_list();
        let new = list.last().unwrap();
        assert_eq!((new.id, new.workspace_id), (8, Some(42)));
        assert!(new.is_focused);
        assert_eq!(state.focused_window().unwrap().title, "w8");
        assert_eq!(
            titles(&state),
            vec![t("DP-1", "w2", false), t("DP-2", "w4", false)]
        );
        state.snapshot();
    }

    #[test]
    fn only_changes_are_emitted() {
        let mut state = setup();
        let mut emitted = Emitted::default();
        let first = emitted.update(&state);
        assert!(first.snapshot.is_some() && first.window_list.is_some());
        assert_eq!(first.windows.len(), 2);
        assert!(first.windows.last().unwrap().focused);
        assert!(first.keyboard_layout.is_none());

        let quiet = |updates: Updates| {
            updates.snapshot.is_none()
                && updates.windows.is_empty()
                && updates.window_list.is_none()
                && updates.keyboard_layout.is_none()
        };
        // Identical, and differing only in fields the panel ignores.
        let outputs = state.raw_outputs.clone();
        state.apply(event("outputs", outputs.clone()));
        assert!(quiet(emitted.update(&state)));
        let mut noisy = outputs;
        noisy[0]["commits"] = json!(42);
        state.apply(event("outputs", noisy));
        assert!(quiet(emitted.update(&state)));

        // A title change on one output emits that output only.
        let mut windows = state.raw_windows.clone();
        windows[3]["title"] = json!("renamed");
        state.apply(event("windows", windows));
        let updates = emitted.update(&state);
        assert!(updates.snapshot.is_none() && updates.window_list.is_some());
        assert_eq!(updates.windows.len(), 1);
        assert_eq!(updates.windows[0].title, "renamed");

        state.apply(event(
            "keyboard_layout",
            json!({"names": ["US", "Swedish"], "current_index": 1}),
        ));
        let layout = emitted.update(&state).keyboard_layout.unwrap();
        assert_eq!(
            (layout.layout_name.as_str(), layout.layout_count),
            ("Swedish", Some(2))
        );
    }

    #[test]
    fn invalid_layout_index_keeps_the_last_valid_layout() {
        let mut state = setup();
        let layout = |index: Value| {
            event(
                "keyboard_layout",
                json!({
                    "names": ["US", "Swedish"], "current_index": index
                }),
            )
        };
        assert!(state.apply(layout(json!(1))));
        let previous = state.keyboard_layout.clone();
        for index in [json!(-1), json!(2), Value::Null] {
            assert!(!state.apply(layout(index)));
            assert_eq!(state.keyboard_layout, previous);
        }
    }

    #[test]
    fn keyboard_layout_is_unknown_until_reported() {
        let mut state = setup();
        assert_eq!(state.keyboard_layout, None);
        assert!(state.apply(event("overview", json!({"open": true, "mode": "spread"}))));
        assert!(state.overview_open);
        assert!(!state.apply(json!({"err": "unknown subscription event: foo"})));
    }

    #[test]
    fn partial_lines_wait_for_the_rest() {
        let state = RwLock::new(UmbrielState::default());
        let line = event("overview", json!({"open": true})).to_string();
        let (head, tail) = line.split_at(10);
        let mut buffer = head.as_bytes().to_vec();
        assert!(!UmbrielBackend::apply_lines(&mut buffer, &state));
        buffer.extend_from_slice(format!("{tail}\n{head}").as_bytes());
        assert!(UmbrielBackend::apply_lines(&mut buffer, &state));
        assert!(state.read().overview_open);
        assert_eq!(buffer, head.as_bytes());
    }

    #[test]
    fn switch_requests_use_name_or_index_and_output() {
        let mut state = setup();
        assert_eq!(
            state.switch_request(2),
            Some(
                json!({"cmd": "action", "action": "workspace-switch", "workspace": 2, "output": "DP-1"})
            )
        );
        state.apply(event(
            "workspaces",
            json!([workspace(
                5,
                "DP-2",
                2,
                0,
                json!({"named": true, "name": "7"})
            )]),
        ));
        assert_eq!(
            state.switch_request(5),
            Some(json!({"cmd": "action", "action": "workspace-switch", "workspace": "7"}))
        );
        assert_eq!(state.switch_request(1), None);
    }

    #[test]
    fn callbacks_run_without_the_state_lock() {
        let mut state = setup();
        state.apply(event(
            "keyboard_layout",
            json!({"names": ["US"], "current_index": 0}),
        ));
        let state = Arc::new(RwLock::new(state));

        let calls = Arc::new(AtomicUsize::new(0));
        let check: Arc<dyn Fn() + Send + Sync> = {
            let (state, calls) = (Arc::clone(&state), Arc::clone(&calls));
            Arc::new(move || {
                assert!(state.try_write().is_some(), "callback ran under the lock");
                calls.fetch_add(1, Ordering::SeqCst);
            })
        };
        let callbacks = Callbacks {
            workspace: Arc::new({
                let check = Arc::clone(&check);
                move |_| check()
            }),
            window: Arc::new({
                let check = Arc::clone(&check);
                move |_| check()
            }),
            keyboard_layout: Some(Arc::new({
                let check = Arc::clone(&check);
                move |_| check()
            })),
            window_list: Some(Arc::new(move |_| check())),
        };

        UmbrielBackend::emit(&state, &callbacks, &mut Emitted::default());

        // One snapshot, one window update per output, the window list and
        // the keyboard layout.
        assert_eq!(calls.load(Ordering::SeqCst), 5);
    }
}
