//! Knock desktop shell (SPEC.md §7.1, §7.2): the strip window (§9.1-9.3), the
//! local server (§8.1), the pipeline and its effect runner, the tray (§9.7)
//! and the §8.5 commands and events.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Tests only: the §8.5 commands, the ACL and the UI must agree.
#[cfg(test)]
mod acl;
mod diagnostics;
mod hooks;
mod jump;
mod log;
mod pipeline;
mod platform;
mod server;
mod settings;
mod snapshot;
mod strip;
mod tray;

use pipeline::{Msg, Out, SessionsChanged, Shared};
use platform::{Monitor, Platform, WindowsPlatform};
use serde_json::{Value, json};
use settings::Settings;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use strip::{Region, Strip};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_notification::NotificationExt;

/// About 30 cursor reads a second (§9.3).
const POLL: Duration = Duration::from_millis(33);
/// FR-15: the strip is re-placed this often even if no change was heard.
const FALLBACK: Duration = Duration::from_secs(5);
/// After a change was heard, placed again this much later, in case the
/// shell was still settling (the taskbar sliding, a display waking).
const RECHECK: Duration = Duration::from_millis(500);

/// The local server: why it isn't running, and how to stop it.
#[derive(Default)]
struct Listening {
    /// Plain text while the server isn't running (ADR 0023).
    error: Option<&'static str>,
    /// Dropping it stops the running server (Repair replaces it).
    stop: Option<tokio::sync::oneshot::Sender<()>>,
}

/// What the commands share. Reads come from [`Shared`]; changes go to the
/// pipeline's owner as messages, so no command waits on a lock it holds.
struct Knock {
    tx: Sender<Msg>,
    shared: Shared,
    platform: Arc<dyn Platform>,
    strip: Arc<Mutex<Strip>>,
    /// Set to have the strip placed again at once (FR-15).
    moved: Arc<AtomicBool>,
    /// Claude Code hook setup (§8.2).
    hooks: hooks::Setup,
    server: Arc<Mutex<Listening>>,
    /// One Repair at a time.
    repairing: Mutex<()>,
    /// `%APPDATA%\Knock`.
    dir: PathBuf,
    /// The user had never finished setup when the app started, that is
    /// `launchAtSignIn` was `null` (§8.6, ADR 0039). `setup_status()` reports
    /// it as `firstRun`, which titles setup's Welcome screen.
    first_run: bool,
}

/// Locks, ignoring poisoning: every value here stays usable.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// §8.5: the current `{ rev, sessions }`, as in `sessions-changed`. The
/// overlay calls it when it loads. An `away-summary` sent before that is
/// not sent again (§8.5 has no command for it); it is only logged.
#[tauri::command]
fn get_sessions(k: tauri::State<'_, Knock>) -> SessionsChanged {
    let p = pipeline::read(&k.shared);
    if p.away_pending {
        tracing::info!("overlay loaded with an away summary pending; not sent again");
    }
    p.sessions.clone()
}

/// §8.5, §9.5, §9.6: focuses the session's window, then acknowledges it
/// (ADR 0016). Sync, so it runs on the main thread, the one that received
/// the click.
#[tauri::command]
fn jump_to_session(id: String, k: tauri::State<'_, Knock>) {
    jump(&k, id, "strip");
}

/// A session with no known process or window only acknowledges (§9.5).
fn jump(k: &Knock, id: String, via: &str) {
    let info = pipeline::read(&k.shared).jump.get(&id).cloned();
    match info {
        None => tracing::info!(session = ?id, via, "jump: no process"),
        Some((process, project)) => {
            let t = Instant::now();
            // Looked up again on every jump: the window may have closed or moved.
            match k.platform.find_window(process, &project) {
                None => tracing::info!(session = ?id, via, "jump: no window"),
                Some(target) => {
                    let front = k.platform.focus_window(target.window);
                    tracing::info!(
                        session = ?id,
                        via,
                        precision = ?target.precision,
                        front,
                        took_us = t.elapsed().as_micros() as u64,
                        "jump"
                    );
                }
            }
        }
    }
    let _ = k.tx.send(Msg::Ack(id));
}

/// §8.5: mark Ready as reviewed (`user.ack`).
#[tauri::command]
fn acknowledge(id: String, k: tauri::State<'_, Knock>) {
    let _ = k.tx.send(Msg::Ack(id));
}

/// §8.5: dismiss Failed or ended (`user.dismiss`).
#[tauri::command]
fn dismiss(id: String, k: tauri::State<'_, Knock>) {
    let _ = k.tx.send(Msg::Dismiss(id));
}

/// §8.5, FR-9, ADR 0034: the away card folded away (a click or 60 s).
#[tauri::command]
fn dismiss_away_summary(k: tauri::State<'_, Knock>) {
    let _ = k.tx.send(Msg::DismissAway);
}

/// §8.5, ADR 0003: replaces the strip's hit regions; empty means fully
/// click-through.
#[tauri::command]
fn set_hit_regions(regions: Vec<Region>, k: tauri::State<'_, Knock>) {
    lock(&k.strip).regions = regions;
}

/// §8.5, §9.2: the size the UI needs, in logical px. The strip keeps its
/// bottom-right corner and is at most 6 slots wide; width 0 (no sessions)
/// leaves a zero-width strip. The placement thread moves it within one
/// poll tick, on the chosen display, never activating it (§9.1).
#[tauri::command]
fn request_strip_size(width: f64, height: f64, k: tauri::State<'_, Knock>) -> Result<(), String> {
    strip::clamp(width, height, 1.0, 1.0).ok_or("width and height must be numbers of 0 or more")?;
    lock(&k.strip).want = Some((width, height));
    k.moved.store(true, Ordering::Relaxed);
    Ok(())
}

/// §9.2, FR-15: puts the strip where [`strip::layout`] says for the current
/// settings and displays, if it isn't there already. Holds no lock while
/// moving the window, so a command on the main thread can't deadlock it.
fn reposition(p: &dyn Platform, strip: &Mutex<Strip>, shared: &Shared) {
    let (monitor, slot) = {
        let s = &pipeline::read(shared).settings;
        (s.monitor.clone(), s.size.height())
    };
    let want = lock(strip).want;
    let Some(l) = strip::layout(&monitor, &p.displays(), p.taskbar(), want, slot) else {
        tracing::warn!("no display found; strip not placed");
        return;
    };
    let was = std::mem::replace(&mut lock(strip).fell_back, l.fell_back);
    if l.fell_back && !was {
        tracing::warn!("chosen monitor not connected; strip on the primary");
    }
    if p.strip_rect() != Some(l.rect) {
        if let Err(e) = p.place_strip(l.rect) {
            tracing::warn!(kind = ?e.kind(), "strip not placed");
            return;
        }
        tracing::info!(rect = ?l.rect, scale = l.scale, "strip placed");
    }
    let mut s = lock(strip);
    (s.rect, s.scale) = (l.rect, l.scale);
}

/// §8.6.
#[tauri::command]
fn get_settings(k: tauri::State<'_, Knock>) -> Settings {
    pipeline::read(&k.shared).settings.clone()
}

/// §8.6: merges `patch`, validates, saves, applies at once and emits
/// `settings-changed`. Async, so the main thread never waits on the owner.
/// `launchAtSignIn: true/false` also adds or removes the sign-in entry
/// (§9.7), in step with the save (`pipeline::Core`).
#[tauri::command]
async fn update_settings(
    patch: serde_json::Value,
    k: tauri::State<'_, Knock>,
) -> Result<Settings, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    let stopping = || "Knock is shutting down.".to_string();
    let msg = Msg::Settings {
        patch,
        reply: Some(tx),
    };
    k.tx.send(msg).map_err(|_| stopping())?;
    rx.await.map_err(|_| stopping())?
}

/// `{ ok: false, message }` for a setup problem, else `ok(t)`.
fn reply<T>(r: Result<T, hooks::Problem>, ok: impl FnOnce(T) -> Value) -> Value {
    match r {
        Ok(t) => ok(t),
        Err(p) => {
            tracing::info!(problem = ?p, "hook setup stopped");
            json!({ "ok": false, "message": p.message() })
        }
    }
}

/// The real server check (FR-12), off the async workers: it blocks up to 1 s.
async fn server_ok(k: &Knock) -> bool {
    if lock(&k.server).error.is_some() {
        return false;
    }
    let Some((port, token)) = k.hooks.server() else {
        return false;
    };
    let probe = move || server::probe(port, &token);
    tauri::async_runtime::spawn_blocking(probe)
        .await
        .unwrap_or(false)
}

/// §8.5, §10.4. `hooksInstalled` only for the current port and token.
#[tauri::command]
async fn setup_status(k: tauri::State<'_, Knock>) -> Result<Value, String> {
    Ok(json!({
        "firstRun": k.first_run,
        "hooksInstalled": k.hooks.installed().unwrap_or(false),
        "serverOk": server_ok(&k).await,
        "serverError": lock(&k.server).error,
        "monitorCount": k.platform.monitors().len(),
    }))
}

/// §8.1, ADR 0023: a new free port, the same token, the server started
/// there, then `server.json` saved, then the old server (if any) stopped.
/// If any step fails, the old server and `server.json` stay as they were.
/// Claude Code's hooks still name the old port, so the UI runs Connect next.
#[tauri::command]
async fn repair_server(app: AppHandle, k: tauri::State<'_, Knock>) -> Result<Value, String> {
    let _one = lock(&k.repairing);
    let r = server::repair(&k.dir, |cfg, listener| serve(&k, cfg, listener));
    Ok(match r {
        Ok((cfg, stop)) => {
            adopt(&app, &k, cfg, stop);
            tracing::info!("server repaired");
            json!({ "ok": true })
        }
        Err(e) => {
            tracing::warn!(step = ?e.step, kind = ?e.kind(), "server not repaired");
            json!({ "ok": false, "message": server::repair_failed(&e) })
        }
    })
}

/// Starts a server on `listener` with `cfg`'s token, beside any running
/// one. Dropping the returned sender stops it.
fn serve(
    k: &Knock,
    cfg: &server::ServerConfig,
    listener: TcpListener,
) -> std::io::Result<tokio::sync::oneshot::Sender<()>> {
    let (stop, stopped) = tokio::sync::oneshot::channel();
    let (platform, tx, shared) = (Arc::clone(&k.platform), k.tx.clone(), k.shared.clone());
    // Once started, the server can't stop on its own (`server::spawn`).
    server::spawn(cfg.clone(), listener, platform, tx, shared, stopped)?;
    Ok(stop)
}

/// Makes the server [`serve`] started the current one: stops the old one,
/// tells hook setup the port and token, and clears the server error.
fn adopt(
    app: &AppHandle,
    k: &Knock,
    cfg: server::ServerConfig,
    stop: tokio::sync::oneshot::Sender<()>,
) {
    k.hooks.set_server(Some((cfg.port, cfg.token)));
    lock(&k.server).stop = Some(stop);
    server_down(app, k, None);
}

/// Records why the server isn't running (`None`: it is), and shows it in
/// the tray tooltip (ADR 0023).
fn server_down(app: &AppHandle, k: &Knock, error: Option<&'static str>) {
    lock(&k.server).error = error;
    post_tooltip(app, &k.server, &k.shared);
}

/// Sets the tray tooltip from the server error and Needs-you count as they
/// are when the main thread runs it, so whichever post runs last shows the
/// current state.
fn post_tooltip(app: &AppHandle, server: &Arc<Mutex<Listening>>, shared: &Shared) {
    let (h, server, shared) = (app.clone(), Arc::clone(server), shared.clone());
    let _ = app.run_on_main_thread(move || {
        let down = lock(&server).error.is_some();
        let n = (pipeline::read(&shared).sessions.sessions.iter())
            .filter(|v| v.tier == knock_core::Tier::NeedsYou.as_str())
            .count();
        if let Some(icon) = h.tray_by_id("knock") {
            let _ = icon.set_tooltip(Some(tray::tooltip(n, down)));
        }
    });
}

/// §8.5: every display, primary first; `id` is the §8.6 `monitor` value.
#[tauri::command]
async fn setup_list_monitors(k: tauri::State<'_, Knock>) -> Result<Vec<Monitor>, String> {
    Ok(k.platform.monitors())
}

/// §8.2 step 2: the whole file before and after, token masked. Writes nothing.
#[tauri::command]
async fn setup_preview_hooks(k: tauri::State<'_, Knock>) -> Result<Value, String> {
    Ok(reply(
        k.hooks.preview(),
        |p| json!({ "ok": true, "path": p.path, "before": p.before, "after": p.after }),
    ))
}

/// §8.2 steps 3-7: after the user confirmed the preview.
#[tauri::command]
async fn setup_apply_hooks(k: tauri::State<'_, Knock>) -> Result<Value, String> {
    let r = k.hooks.apply(pipeline::now_ms());
    Ok(reply(r, |backup| json!({ "ok": true, "backup": backup })))
}

/// §8.2 removal.
#[tauri::command]
async fn setup_remove_hooks(k: tauri::State<'_, Knock>) -> Result<Value, String> {
    let r = k.hooks.remove(pipeline::now_ms());
    Ok(reply(r, |backup| json!({ "ok": true, "backup": backup })))
}

#[derive(serde::Serialize)]
struct Check {
    id: &'static str,
    label: &'static str,
    ok: bool,
    detail: String,
}

/// §8.5: the health check's results. `get_diagnostics()` quotes these, so
/// there is one copy of the checks (ADR 0038).
#[tauri::command]
async fn run_health_check(k: tauri::State<'_, Knock>) -> Result<Vec<Check>, String> {
    Ok(health(&k).await)
}

/// §8.5, §11 rule 8, ADR 0038: Knock's version for the Settings line, and
/// the plain text **Copy diagnostics** puts on the clipboard. Nothing is
/// sent anywhere. The text is built by [`diagnostics::text`], which holds
/// only what ADR 0038 lists.
#[tauri::command]
async fn get_diagnostics(k: tauri::State<'_, Knock>) -> Result<Value, String> {
    let checks = health(&k).await;
    let os = k.platform.windows_version();
    let displays = k.platform.displays();
    let version = env!("CARGO_PKG_VERSION");
    let p = pipeline::read(&k.shared);
    Ok(diagnostics::reply(&diagnostics::Facts {
        version,
        os,
        checks: &checks,
        sessions: &p.sessions.sessions,
        settings: &p.settings,
        displays: &displays,
    }))
}

/// FR-12: real checks, in plain language, with no path but the file name
/// and no token.
async fn health(k: &Knock) -> Vec<Check> {
    let hooks = match k.hooks.status() {
        Ok(hooks::Hooks::Installed) => {
            (true, "Knock is in your Claude Code settings (settings.json).".into())
        }
        Ok(hooks::Hooks::Stale) => (
            false,
            "Claude Code still points at Knock's old connection. Run setup again.".into(),
        ),
        Ok(hooks::Hooks::Missing) => (
            false,
            "Knock isn't in your Claude Code settings (settings.json), or its entry is out of date. Run setup to connect it."
                .into(),
        ),
        Err(p) => (false, p.message().to_string()),
    };
    let server = match server_ok(k).await {
        true => (
            true,
            "Knock is listening for Claude Code, on this computer only.".into(),
        ),
        false => (
            false,
            "Knock isn't listening for Claude Code. Choose Repair to fix it.".into(),
        ),
    };
    let last = pipeline::read(&k.shared).last_event_at;
    let event = match last {
        Some(t) => (
            true,
            format!(
                "Knock last heard from Claude Code {}.",
                ago(pipeline::now_ms().saturating_sub(t))
            ),
        ),
        None => (
            false,
            "Knock hasn't heard from Claude Code since it started. Send a message in a Claude Code window, then check again."
                .into(),
        ),
    };
    let check = |id, label, (ok, detail): (bool, String)| Check {
        id,
        label,
        ok,
        detail,
    };
    vec![
        check("hooks", "Connected to Claude Code", hooks),
        check("server", "Listening for Claude Code", server),
        check("lastEvent", "Last event from Claude Code", event),
    ]
}

/// "just now", "5 minutes ago", "1 hour ago", "2 days ago".
fn ago(ms: u64) -> String {
    let s = ms / 1000;
    let (n, unit) = match s {
        0..60 => return "just now".into(),
        60..3600 => (s / 60, "minute"),
        3600..86_400 => (s / 3600, "hour"),
        _ => (s / 86_400, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

/// What Settings says when the shell wouldn't start a browser. Plain words,
/// and nothing about why beyond that: the kind goes to the log only (§11
/// rule 5).
const NO_BROWSER: &str = "Knock couldn't open your browser. \
    The releases page is at github.com/bandaranayake/knock/releases.";

/// §8.5, ADR 0045: the **Check for a newer version** link opens Knock's
/// releases page in the user's default browser. The address is
/// [`platform::RELEASES_URL`], a constant, so the command takes no argument
/// and no caller can name another one. Knock makes no request itself (§11
/// rule 7): it hands the address to the shell, which starts the browser.
///
/// `{ ok: true }`, or `{ ok: false, message }` as the setup and Repair
/// commands report a failure, so Settings can say something in plain words
/// instead of looking as if nothing happened.
#[tauri::command]
async fn open_releases_page(k: tauri::State<'_, Knock>) -> Result<Value, String> {
    let platform = Arc::clone(&k.platform);
    // Off the async workers: handing a URL to the shell can block while the
    // browser starts.
    let r = tauri::async_runtime::spawn_blocking(move || open_releases(&*platform)).await;
    Ok(r.unwrap_or_else(|_| {
        tracing::warn!("releases page not opened");
        json!({ "ok": false, "message": NO_BROWSER })
    }))
}

/// [`open_releases_page`] without the window: the whole reply, so the one
/// address and the failure wording are tested without starting a browser.
fn open_releases(p: &dyn Platform) -> Value {
    match p.open_in_browser(platform::RELEASES_URL) {
        Ok(()) => json!({ "ok": true }),
        // The kind only: no address, no path, no body (§11 rule 5).
        Err(e) => {
            tracing::warn!(kind = ?e.kind(), "releases page not opened");
            json!({ "ok": false, "message": NO_BROWSER })
        }
    }
}

/// §10.4 step 5: a simulated session knocks, with its toast, then leaves.
#[tauri::command]
fn play_test_knock(k: tauri::State<'_, Knock>) {
    let _ = k.tx.send(Msg::TestKnock);
}

/// Opens the settings window, or brings it back if it is open. `query`:
/// `setup=1` starts the setup flow (§10.4), `repair=1` the Repair screen
/// (ADR 0023), empty the settings. A normal, focusable window, unlike the
/// strip. From an event handler, call it off the main thread: creating a
/// window there deadlocks on Windows.
fn open_settings(app: &AppHandle, query: &str) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = (w.unminimize(), w.show(), w.set_focus());
        return;
    }
    let url = match query {
        "" => "/settings/index.html".to_string(),
        q => format!("/settings/index.html?{q}"),
    };
    let built = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App(url.into()))
        .title("Knock Settings")
        .inner_size(640.0, 720.0)
        .min_inner_size(420.0, 480.0)
        .center()
        .build();
    if built.is_err() {
        tracing::warn!("settings window not opened");
    }
}

/// The effect runner's output side, on the owner thread. Tray and menu
/// setters wait for the main thread, so they are posted to it rather than
/// called here: a command on the main thread may be waiting on the owner.
fn apply(
    app: &AppHandle,
    tray: &tray::Tray,
    out: Out,
    server: &Arc<Mutex<Listening>>,
    shared: &Shared,
    moved: &AtomicBool,
) {
    match out {
        Out::Toast {
            session,
            title,
            body,
        } => {
            let toast = app.notification().builder().title(title).body(body);
            // The session id comes back on a click (ADR 0015).
            if toast.extra("session", session).show().is_err() {
                tracing::warn!("toast not shown");
            }
        }
        Out::Sessions(payload) => {
            let _ = app.emit_to("strip", "sessions-changed", payload);
        }
        Out::Away(payload) => {
            let _ = app.emit_to("strip", "away-summary", payload);
        }
        Out::Settings(settings) => {
            // A new `monitor` or `size` moves the strip at once.
            moved.store(true, Ordering::Relaxed);
            let (item, on) = (tray.pause.clone(), settings.pause_notifications);
            let _ = app.run_on_main_thread(move || {
                let _ = item.set_checked(on);
            });
            let _ = app.emit(
                "settings-changed",
                serde_json::json!({ "settings": settings }),
            );
        }
        Out::Tray(n) => {
            let icon = tray.icon.clone();
            let _ = app.run_on_main_thread(move || {
                let _ = icon.set_icon(tray::badge(n));
            });
            post_tooltip(app, server, shared);
        }
    }
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Created hidden; shown by the platform layer only once its §9.1 styles
    // and position are applied (below). Never call anything that focuses it.
    let url = WebviewUrl::App("/overlay/index.html".into());
    let window = WebviewWindowBuilder::new(app, "strip", url)
        .title("Knock")
        .visible(false)
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focusable(false)
        .focused(false)
        .resizable(false)
        .shadow(false)
        .no_redirection_bitmap(true)
        .build()?;
    let platform: Arc<dyn Platform> = Arc::new(WindowsPlatform::new(&window)?);

    let dir = settings::data_dir()?;
    let shared = Shared::default();
    let now = pipeline::now_ms();
    let core = pipeline::Core::new(
        dir.clone(),
        Some(Arc::clone(&platform)),
        shared.clone(),
        now,
        platform::local_minute(),
    );
    // §8.6, ADR 0039: the user has never finished setup while
    // `launchAtSignIn` is `null`. `setup_status().firstRun` and the rule for
    // opening setup by itself ([`at_start`]) read the same value, so the
    // Welcome screen can't say "Set up Knock again" for a setup that was
    // never finished. Read once, before any window or command can change it.
    let sign_in = pipeline::read(&shared).settings.launch_at_sign_in;
    let first_run = setup_unfinished(sign_in);
    let (tx, rx) = std::sync::mpsc::channel();
    let tray = tray::build(app.handle(), tx.clone(), shared.clone())?;
    let listening = Arc::new(Mutex::new(Listening::default()));
    let moved = Arc::new(AtomicBool::new(false));
    let handle = app.handle().clone();
    let (l, sh, m) = (Arc::clone(&listening), shared.clone(), Arc::clone(&moved));
    std::thread::Builder::new()
        .name("knock-pipeline".into())
        .spawn(move || pipeline::run(core, rx, |out| apply(&handle, &tray, out, &l, &sh, &m)))?;

    // A click on the on-screen toast jumps to its session (ADR 0015). The
    // handler runs on the plugin's thread; the jump runs on the main one.
    let handle = app.handle().clone();
    app.notification().on_action(move |a| {
        let session = (a.notification())
            .and_then(|n| n.extra().get("session"))
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let (Some(id), "tap") = (session, a.action_id()) else {
            return;
        };
        let h = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            if let Some(k) = h.try_state::<Knock>() {
                jump(&k, id, "toast");
            }
        });
    })?;

    let spec = knock_core::Adapter::hooks(&knock_core::ClaudeCode { users: vec![] });
    let claude = hooks::claude_settings();
    tracing::info!(
        path_set = claude.is_some(),
        test_file = cfg!(debug_assertions) && claude.is_some(),
        "claude settings file"
    );
    let mut hooks = hooks::Setup::new(spec, claude, dir.join("backups"), None);
    hooks.guard = hooks::guarded();

    let strip = Arc::new(Mutex::new(Strip {
        rect: strip::Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        scale: 1.0,
        regions: Vec::new(),
        want: None,
        fell_back: false,
    }));
    let k = Knock {
        tx,
        shared,
        platform,
        strip,
        moved,
        hooks,
        server: listening,
        repairing: Mutex::new(()),
        dir,
        first_run,
    };

    // If the server can't start, Knock keeps running and says why (§8.1,
    // ADR 0023). The log keeps the step and the real error kind, never a
    // path or a body (§11.5).
    let started = server::listen(&k.dir).and_then(|(cfg, listener)| {
        let stop = serve(&k, &cfg, listener)?;
        adopt(app.handle(), &k, cfg, stop);
        Ok(())
    });
    if let Err(e) = &started {
        tracing::error!(step = ?e.step, kind = ?e.kind(), "server failed to start");
        server_down(app.handle(), &k, Some(server::start_failed(e)));
    }

    let (p, s, sh) = (&*k.platform, &*k.strip, &k.shared);
    tracing::info!(displays = ?p.displays(), taskbar = ?p.taskbar(), "displays");
    reposition(p, s, sh);
    p.show_strip();
    // Display, DPI, work-area and taskbar messages reach the strip's window
    // on this (main) thread.
    p.watch_displays(Arc::clone(&k.moved));

    let (p, s, sh, moved) = (
        Arc::clone(&k.platform),
        Arc::clone(&k.strip),
        k.shared.clone(),
        Arc::clone(&k.moved),
    );
    std::thread::Builder::new()
        .name("knock-strip".into())
        .spawn(move || {
            let (mut due, mut again) = (Instant::now() + FALLBACK, false);
            loop {
                std::thread::sleep(POLL);
                // FR-15: within one tick of a change, again shortly after,
                // and every 5 s anyway.
                let now = Instant::now();
                if moved.swap(false, Ordering::Relaxed) {
                    (due, again) = (now, true);
                }
                if now >= due {
                    reposition(&*p, &s, &sh);
                    let wait = if std::mem::take(&mut again) {
                        RECHECK
                    } else {
                        FALLBACK
                    };
                    due = now + wait;
                }
                let inside = p.cursor_pos().is_some_and(|c| {
                    let s = lock(&s);
                    strip::hit(&s.regions, s.rect, s.scale, c)
                });
                // Every tick, so styles tao rewrites are repaired within one
                // tick (ADR 0001). It writes only when they differ.
                p.set_click_through(!inside);
            }
        })?;

    // §10.4, ADR 0039: setup opens by itself only until the user has
    // answered its "Start Knock when you sign in?" step; Repair first if the
    // server isn't running (ADR 0023).
    let installed = k.hooks.installed().unwrap_or(false);
    // `first_run` is "setup never finished", the same value `at_start` uses.
    tracing::info!(
        first_run,
        installed,
        server = started.is_ok(),
        "setup status"
    );
    app.manage(k);
    match at_start(started.is_ok(), installed, sign_in) {
        AtStart::Repair => open_settings(app.handle(), "repair=1"),
        AtStart::Setup => open_settings(app.handle(), "setup=1"),
        AtStart::Nothing => {}
    }
    Ok(())
}

/// What opens by itself when Knock starts.
#[derive(Debug, PartialEq, Eq)]
enum AtStart {
    /// The server couldn't start, so the Repair screen (ADR 0023).
    Repair,
    /// Setup, because the user hasn't answered it yet (ADR 0039).
    Setup,
    /// Nothing: Knock starts quietly. Settings and the health check say if
    /// it isn't connected to Claude Code, and setup can be reopened there.
    Nothing,
}

/// ADR 0039: setup opens by itself only while `launch_at_sign_in` is `null`,
/// that is, while the user has never answered setup's step 4 (§8.6, §10.4).
/// This covers a first run and a setup closed before that step, so one
/// closed by accident is offered again. Whether Knock's hooks are installed
/// is deliberately not read: after the user has finished setup once, Knock
/// starts quietly even when it is not connected to Claude Code, including
/// after **Remove Knock from Claude Code**. A server that can't start comes
/// first either way (ADR 0023).
fn at_start(server_ok: bool, _hooks_installed: bool, launch_at_sign_in: Option<bool>) -> AtStart {
    match (server_ok, setup_unfinished(launch_at_sign_in)) {
        (false, _) => AtStart::Repair,
        (true, true) => AtStart::Setup,
        (true, false) => AtStart::Nothing,
    }
}

/// The user has never finished setup: `launchAtSignIn` is still `null`
/// (§8.6). The one rule for both `setup_status().firstRun`, which titles
/// setup's Welcome screen, and [`at_start`], so a setup that is offered
/// again is never greeted with "Set up Knock again".
fn setup_unfinished(launch_at_sign_in: Option<bool>) -> bool {
    launch_at_sign_in.is_none()
}

fn main() {
    log::init();
    tauri::Builder::default()
        // First, so a second launch exits before anything else starts (§9.7).
        // It brings Settings to the front instead: an open setup or Repair
        // screen is focused, not replaced; the strip is never focused (§9.1).
        // The plugin lets this instance take the foreground from the second.
        // Its arguments and folder are not logged (§11.5).
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tracing::info!("second launch: opening settings");
            // Off the main thread: creating a window in this callback (a
            // window procedure) deadlocks on Windows.
            let app = app.clone();
            std::thread::spawn(move || open_settings(&app, ""));
        }))
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            get_sessions,
            jump_to_session,
            acknowledge,
            dismiss,
            dismiss_away_summary,
            set_hit_regions,
            request_strip_size,
            get_settings,
            update_settings,
            setup_status,
            setup_list_monitors,
            setup_preview_hooks,
            setup_apply_hooks,
            setup_remove_hooks,
            run_health_check,
            get_diagnostics,
            play_test_knock,
            repair_server,
            open_releases_page,
        ])
        .setup(setup)
        .run(tauri::generate_context!())
        .expect("error while running Knock");
}

#[cfg(test)]
mod tests {
    use super::{AtStart, at_start, setup_unfinished};
    use crate::platform::{FakePlatform, Platform, RELEASES_URL};

    /// ADR 0045: the link asks the shell once, for the one constant address,
    /// and the reply says so. The fake records the call, so no test opens a
    /// browser window.
    #[test]
    fn the_releases_link_asks_the_shell_once_for_the_one_address() {
        let fake = FakePlatform::default();
        let got = super::open_releases(&fake as &dyn Platform);
        assert_eq!(got, serde_json::json!({ "ok": true }));
        assert_eq!(
            *fake.opened.lock().unwrap(),
            [RELEASES_URL],
            "exactly one call, with the constant"
        );
        assert!(RELEASES_URL.starts_with("https://github.com/"));
    }

    /// A shell that won't open it is reported, not swallowed: the UI gets
    /// `ok: false` and plain words, and the words hold no path and no
    /// address the user can't read aloud (§11 rule 5).
    #[test]
    fn a_shell_that_refuses_is_reported_in_plain_words() {
        let fake = FakePlatform::default();
        *fake.open_fails.lock().unwrap() = true;
        let got = super::open_releases(&fake as &dyn Platform);
        assert_eq!(got["ok"], serde_json::json!(false));
        let message = got["message"].as_str().expect("a message");
        assert!(message.starts_with("Knock couldn't open your browser."));
        assert!(!message.contains('\\'), "{message}");
        assert!(!message.contains("https://"), "{message}");
        assert_eq!(got.as_object().map(|o| o.len()), Some(2), "no other field");
        // Still asked exactly once, and still only the constant.
        assert_eq!(*fake.opened.lock().unwrap(), [RELEASES_URL]);
    }

    /// `setup_status().firstRun` titles setup's Welcome screen, so it has to
    /// mean the same as "setup opens by itself": a setup that was closed
    /// before its last step is offered again and must still say "Welcome to
    /// Knock" (the 2026-11-18 review of efaecac, finding 4). It used to mean
    /// "settings.json didn't exist", which that user already has.
    #[test]
    fn first_run_means_setup_was_never_finished() {
        assert!(setup_unfinished(None), "never answered");
        assert!(!setup_unfinished(Some(true)), "answered yes");
        assert!(!setup_unfinished(Some(false)), "answered no");
        // The same rule as the one that re-opens setup, for every answer.
        for answer in [None, Some(true), Some(false)] {
            let offered = at_start(true, true, answer) == AtStart::Setup;
            assert_eq!(offered, setup_unfinished(answer), "{answer:?}");
        }
    }

    /// ADR 0039: setup opens by itself only until the user has answered its
    /// "Start Knock when you sign in?" step.
    #[test]
    fn setup_opens_by_itself_only_until_it_has_been_finished_once() {
        // Setup never finished (a first run, or a window closed before step
        // 4): it is offered again, whatever the hooks say.
        for installed in [true, false] {
            assert_eq!(
                at_start(true, installed, None),
                AtStart::Setup,
                "{installed}"
            );
        }
        // Finished: Knock starts quietly from now on, even after the user
        // chose Remove Knock from Claude Code, and whichever answer it was.
        for answer in [Some(true), Some(false)] {
            assert_eq!(at_start(true, true, answer), AtStart::Nothing, "{answer:?}");
            assert_eq!(
                at_start(true, false, answer),
                AtStart::Nothing,
                "hooks removed: still quiet"
            );
        }
        // The server can't start: the Repair screen comes first either way
        // (ADR 0023), including on a first run.
        for answer in [None, Some(true), Some(false)] {
            for installed in [true, false] {
                assert_eq!(at_start(false, installed, answer), AtStart::Repair);
            }
        }
    }

    #[test]
    fn ago_in_plain_words() {
        let (s, m, h, d) = (1000, 60_000, 3_600_000, 86_400_000);
        assert_eq!(super::ago(0), "just now");
        assert_eq!(super::ago(59 * s), "just now");
        assert_eq!(super::ago(m), "1 minute ago");
        assert_eq!(super::ago(59 * m + 59 * s), "59 minutes ago");
        assert_eq!(super::ago(h), "1 hour ago");
        assert_eq!(super::ago(23 * h), "23 hours ago");
        assert_eq!(super::ago(2 * d), "2 days ago");
    }
}
