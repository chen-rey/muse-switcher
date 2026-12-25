mod crypto_backup;
mod group_engine;
mod group_thread;
mod local_bridge;
mod manager;
mod mcp_gateway;
mod models;
mod muse_code;
mod muse_code_proxy;
mod muse_scripts;
mod proxy_relay;
mod relay;
mod relay_vault;
mod updater;
mod usage;

use manager::AppManager;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, State};

static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);
static EXIT_TEARDOWN_STARTED: AtomicBool = AtomicBool::new(false);

/// Put this process in a Windows Job Object with
/// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, so every child process we
/// spawn (above all the `msedgewebview2.exe` processes) is killed by
/// the OS when this process dies for any reason -- clean exit, crash,
/// or being killed from Task Manager. Without this, orphaned WebView2
/// processes with visible windows survived the host and froze the
/// desktop.
///
/// `JOB_OBJECT_LIMIT_BREAKAWAY_OK` is set as well so children that must
/// outlive us (the update installer, a freshly opened system browser)
/// can opt out explicitly with `CREATE_BREAKAWAY_FROM_JOB`; children
/// that do not ask (WebView2) stay in the job.
///
/// The `windows` crate is only a transitive dependency of Tauri here,
/// so this uses raw Win32 FFI like the hotkey code below instead of
/// adding a direct dependency. Any failure is logged and ignored:
/// the app must still start (e.g. when an outer job forbids nesting).
#[cfg(windows)]
fn install_kill_on_close_job() {
  use std::ffi::c_void;
  use std::sync::atomic::AtomicUsize;

  // The job handle is intentionally leaked for the life of the
  // process: closing the last handle is exactly what triggers the
  // kill, and the OS closes it when this process dies.
  static JOB_HANDLE: AtomicUsize = AtomicUsize::new(0);

  #[repr(C)]
  #[allow(dead_code)] // layout-only: fields are read by Win32, not Rust
  struct JobObjectBasicLimitInformation {
    per_process_user_time_limit: i64,
    per_job_user_time_limit: i64,
    limit_flags: u32,
    minimum_working_set_size: usize,
    maximum_working_set_size: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
  }

  #[repr(C)]
  #[allow(dead_code)] // layout-only: fields are read by Win32, not Rust
  struct IoCounters {
    read_operation_count: u64,
    write_operation_count: u64,
    other_operation_count: u64,
    read_transfer_count: u64,
    write_transfer_count: u64,
    other_transfer_count: u64,
  }

  #[repr(C)]
  #[allow(dead_code)] // layout-only: fields are read by Win32, not Rust
  struct JobObjectExtendedLimitInformation {
    basic_limit_information: JobObjectBasicLimitInformation,
    io_info: IoCounters,
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory_used: usize,
    peak_job_memory_used: usize,
  }

  #[link(name = "kernel32")]
  extern "system" {
    fn CreateJobObjectW(job_attributes: *mut c_void, name: *const u16) -> *mut c_void;
    fn SetInformationJobObject(
      job: *mut c_void,
      info_class: i32,
      info: *mut c_void,
      info_length: u32,
    ) -> i32;
    fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetLastError() -> u32;
  }

  const JOB_OBJECT_LIMIT_BREAKAWAY_OK: u32 = 0x0000_0800;
  const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
  // JOBOBJECTINFOCLASS::JobObjectExtendedLimitInformation
  const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: i32 = 9;

  unsafe {
    let job = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
    if job.is_null() {
      eprintln!(
        "muse-switcher: CreateJobObjectW failed (error {}), continuing without job object",
        GetLastError()
      );
      return;
    }
    let mut info: JobObjectExtendedLimitInformation = std::mem::zeroed();
    info.basic_limit_information.limit_flags =
      JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK;
    let info_len = std::mem::size_of::<JobObjectExtendedLimitInformation>() as u32;
    if SetInformationJobObject(
      job,
      JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
      &mut info as *mut _ as *mut c_void,
      info_len,
    ) == 0
    {
      eprintln!(
        "muse-switcher: SetInformationJobObject failed (error {}), continuing without job object",
        GetLastError()
      );
      // Nothing is assigned to the job yet, so closing is safe.
      let _ = CloseHandle(job);
      return;
    }
    if AssignProcessToJobObject(job, GetCurrentProcess()) == 0 {
      eprintln!(
        "muse-switcher: AssignProcessToJobObject failed (error {}), continuing without job object",
        GetLastError()
      );
      let _ = CloseHandle(job);
      return;
    }
    JOB_HANDLE.store(job as usize, Ordering::SeqCst);
  }
}

#[cfg(not(windows))]
fn install_kill_on_close_job() {}

/// Explicit exit teardown: close every webview (manager + account
/// children) and only then exit, instead of relying on process death
/// to reap WebView2.
///
/// Runs on a dedicated thread because `Webview::close()` merely queues
/// a task on the main-thread event loop; waiting for that queue from
/// the main thread itself (tray handler / `RunEvent` callback) would
/// deadlock. The marker task queued after the closes proves the main
/// thread processed them (dropping each wry webview, which closes its
/// WebView2 controller). The wait is bounded: if the main thread is
/// wedged we still exit after 2.5s, and the kill-on-close job object
/// is the backstop for any surviving child process.
fn begin_exit_teardown(app: AppHandle, code: i32) {
  if EXIT_TEARDOWN_STARTED.swap(true, Ordering::SeqCst) {
    return;
  }
  QUIT_REQUESTED.store(true, Ordering::SeqCst);
  std::thread::spawn(move || {
    if let Some(win) = app.get_window("main") {
      let _ = win.hide();
    }
    for (_, webview) in app.webviews() {
      let _ = webview.close();
    }
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    if app
      .run_on_main_thread(move || {
        let _ = tx.send(());
      })
      .is_ok()
    {
      let _ = rx.recv_timeout(std::time::Duration::from_millis(2500));
    }
    if let Some(tray) = app.remove_tray_by_id("muse-switcher-tray") {
      let _ = tray.set_visible(false);
    }
    app.exit(code);
  });
}

#[tauri::command]
async fn muse_dispatch(
  app: AppHandle,
  mgr: State<'_, Arc<AppManager>>,
  webview: tauri::Webview,
  method: String,
  args: Vec<Value>,
) -> Result<Value, String> {
  if webview.label() != "manager" {
    return Err("仅主管理视图可调用本地桥接".into());
  }
  mgr.dispatch(&app, &method, args).await
}

fn toggle_main_window(app: &AppHandle) {
  if let Some(win) = app.get_window("main") {
    if win.is_visible().unwrap_or(false) && win.is_focused().unwrap_or(false) {
      let _ = win.hide();
    } else {
      let _ = win.unminimize();
      let _ = win.show();
      let _ = win.set_focus();
    }
  }
}

pub fn run() {
  // Fork chen-rey + upstream v1.9.8: a duplicate launch wakes the
  // existing window and exits before spawning anything; the primary
  // instance then installs the P0 kill-on-close job before any child
  // process (WebView2 above all) can spawn.
  if !acquire_single_instance_or_wake_existing() {
    return;
  }
  install_kill_on_close_job();
  let app_version = env!("CARGO_PKG_VERSION").to_string();
  let mgr = Arc::new(AppManager::new(&app_version));

  tauri::Builder::default()
    .plugin(tauri_plugin_notification::init())
    .manage(Arc::clone(&mgr))
    .setup(move |app| {
      let show_item = MenuItemBuilder::with_id("tray_toggle", "Tampilkan / Sembunyikan Muse Switcher").build(app)?;
      let upd_item = MenuItemBuilder::with_id("tray_update", "Cek pembaruan…").build(app)?;
      let quit_item = MenuItemBuilder::with_id("tray_quit", "Keluar Muse Switcher").build(app)?;
      let tray_menu = MenuBuilder::new(app)
        .item(&show_item)
        .item(&upd_item)
        .separator()
        .item(&quit_item)
        .build()?;

      let mgr_tray = Arc::clone(&mgr);
      let mut tray_builder = TrayIconBuilder::with_id("muse-switcher-tray")
        .tooltip("Muse Switcher")
        .menu(&tray_menu)
        .on_menu_event(move |app_handle, ev| match ev.id().as_ref() {
          "tray_toggle" => toggle_main_window(app_handle),
          "tray_update" => {
            let m = Arc::clone(&mgr_tray);
            let a = app_handle.clone();
            tauri::async_runtime::spawn(async move {
              let _ = m.perform_update_check(&a, false).await;
            });
          }
          "tray_quit" => {
            // P0 teardown (fork) wins over upstream's direct exit;
            // tray removal happens inside begin_exit_teardown.
            begin_exit_teardown(app_handle.clone(), 0);
          }
          _ => {}
        })
        .on_tray_icon_event(|tray, event| {
          if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
          } = event
          {
            toggle_main_window(tray.app_handle());
          }
        });
      if let Some(icon) = app.default_window_icon() {
        tray_builder = tray_builder.icon(icon.clone());
      }
      let _ = tray_builder.build(app)?;

      let main_window = tauri::window::WindowBuilder::new(app, "main")
        .title("Muse Switcher")
        .inner_size(1360.0, 880.0)
        .min_inner_size(980.0, 640.0)
        .build()?;

      if let Some(saved) = mgr.saved_window_bounds_sync() {
        let w = saved.width.max(980);
        let h = saved.height.max(640);
        let visible_on_monitor = main_window
          .available_monitors()
          .ok()
          .map(|mons| {
            mons.iter().any(|mon| {
              let mp = mon.position();
              let ms = mon.size();
              let mx1 = mp.x;
              let my1 = mp.y;
              let mx2 = mp.x.saturating_add(ms.width as i32);
              let my2 = mp.y.saturating_add(ms.height as i32);
              let wx1 = saved.x;
              let wy1 = saved.y;
              let wx2 = saved.x.saturating_add(w as i32);
              let wy2 = saved.y.saturating_add(h as i32);
              let overlap_w = wx2.min(mx2) - wx1.max(mx1);
              let overlap_h = wy2.min(my2) - wy1.max(my1);
              overlap_w >= 120 && overlap_h >= 80
            })
          })
          .unwrap_or(false);
        let _ = main_window.set_size(tauri::PhysicalSize::new(w, h));
        if visible_on_monitor {
          let _ = main_window.set_position(tauri::PhysicalPosition::new(saved.x, saved.y));
        }
        if saved.maximized {
          let _ = main_window.maximize();
        }
      }

      let init_scale = main_window.scale_factor().unwrap_or(1.0);
      let init_phys = main_window
        .inner_size()
        .unwrap_or(tauri::PhysicalSize::new(1360, 880));
      let init_w = (init_phys.width as f64 / init_scale).max(980.0);
      let init_h = (init_phys.height as f64 / init_scale).max(640.0);

      let manager_builder =
        tauri::webview::WebviewBuilder::new("manager", tauri::WebviewUrl::App("index.html".into()))
          .disable_drag_drop_handler()
          .on_navigation(|url| {
            url.scheme() == "tauri"
              || url.domain() == Some("tauri.localhost")
              || (cfg!(dev) && url.host_str() == Some("localhost"))
          });

      let _manager_wv = main_window.add_child(
        manager_builder,
        LogicalPosition::new(0.0, 0.0),
        LogicalSize::new(init_w, init_h),
      )?;

      spawn_global_quick_send_hotkey(app.handle().clone());
      spawn_single_instance_wake_listener(app.handle().clone(), Arc::clone(&mgr));

      let app_for_ev = app.handle().clone();
      let mgr_for_ev = Arc::clone(&mgr);
      main_window.on_window_event(move |event| match event {
        tauri::WindowEvent::Resized(_)
        | tauri::WindowEvent::Moved(_)
        | tauri::WindowEvent::ScaleFactorChanged { .. } => {
          let a = app_for_ev.clone();
          let m = Arc::clone(&mgr_for_ev);
          tauri::async_runtime::spawn(async move {
            m.recompute_bounds(&a).await;
            m.save_window_bounds_from_window(&a, false).await;
          });
        }
        tauri::WindowEvent::CloseRequested { api, .. } => {
          mgr_for_ev.flush_window_bounds_sync(&app_for_ev);
          if !QUIT_REQUESTED.load(Ordering::SeqCst) {
            let minimize = mgr_for_ev.minimize_to_tray_enabled_fast();
            if minimize {
              api.prevent_close();
              if let Some(win) = app_for_ev.get_window("main") {
                let _ = win.hide();
              }
            }
          }
        }
        _ => {}
      });

      let app_boot = app.handle().clone();
      let mgr_boot = Arc::clone(&mgr);
      tauri::async_runtime::spawn(async move {
        mgr_boot.run_startup_tasks(&app_boot).await;
      });

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![muse_dispatch])
    .build(tauri::generate_context!())
    .expect("error while building Muse Switcher Windows app")
    .run(|app_handle, event| {
      // Route every exit path (tray quit is handled above, but also
      // closing the window with minimize-to-tray off, and the
      // updater's `app.exit(0)`) through the explicit webview
      // teardown. `CloseRequested` hide-to-tray is untouched: it
      // never reaches `ExitRequested`.
      if let tauri::RunEvent::ExitRequested { code, api } = event {
        if code == Some(tauri::RESTART_EXIT_CODE) {
          return;
        }
        if !EXIT_TEARDOWN_STARTED.load(Ordering::SeqCst) {
          api.prevent_exit();
          begin_exit_teardown(app_handle.clone(), code.unwrap_or(0));
        }
        // Otherwise the teardown thread's own `app.exit(code)` is
        // what raised this event: let it through.
      }
      // Upstream v1.9.8: drop the tray icon on final exit so no
      // ghost icon lingers in the notification area.
      if matches!(event, tauri::RunEvent::Exit) {
        if let Some(tray) = app_handle.remove_tray_by_id("muse-switcher-tray") {
          let _ = tray.set_visible(false);
        }
      }
    });
}

#[cfg(target_os = "windows")]
static HOTKEY_THREAD_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cfg(target_os = "windows")]
static HOTKEY_PACKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[cfg(target_os = "windows")]
pub fn parse_win32_hotkey(raw: &str) -> Option<(u32, u32)> {
  const MOD_ALT: u32 = 0x0001;
  const MOD_CONTROL: u32 = 0x0002;
  const MOD_SHIFT: u32 = 0x0004;
  const MOD_WIN: u32 = 0x0008;
  const MOD_NOREPEAT: u32 = 0x4000;
  let mut mods: u32 = MOD_NOREPEAT;
  let mut vk: Option<u32> = None;
  for part in raw.split('+').map(str::trim).filter(|s| !s.is_empty()) {
    match part.to_ascii_lowercase().as_str() {
      "ctrl" | "control" => mods |= MOD_CONTROL,
      "alt" | "option" | "opt" => mods |= MOD_ALT,
      "shift" => mods |= MOD_SHIFT,
      "meta" | "cmd" | "command" | "super" | "win" => mods |= MOD_WIN,
      "space" => vk = Some(0x20),
      other => {
        if other.len() == 1 {
          let b = other.as_bytes()[0].to_ascii_uppercase();
          if b.is_ascii_uppercase() || b.is_ascii_digit() {
            vk = Some(b as u32);
          } else {
            return None;
          }
        } else if let Some(num_s) = other.strip_prefix('f') {
          if let Ok(n) = num_s.parse::<u32>() {
            if (1..=12).contains(&n) {
              vk = Some(0x70 + (n - 1));
            } else {
              return None;
            }
          } else {
            return None;
          }
        } else {
          return None;
        }
      }
    }
  }
  let has_primary = (mods & (MOD_CONTROL | MOD_ALT | MOD_WIN)) != 0;
  if !has_primary {
    return None;
  }
  vk.map(|k| (mods, k))
}

#[cfg(target_os = "windows")]
const HOTKEY_REQ_PENDING: u8 = 0;
#[cfg(target_os = "windows")]
const HOTKEY_REQ_COMMITTED: u8 = 1;
#[cfg(target_os = "windows")]
const HOTKEY_REQ_CANCELLED: u8 = 2;

#[cfg(target_os = "windows")]
struct HotkeyRebindReq {
  id: u64,
  mods: u32,
  vk: u32,
  state: std::sync::Arc<std::sync::atomic::AtomicU8>,
  reply: std::sync::mpsc::Sender<bool>,
}

#[cfg(target_os = "windows")]
static HOTKEY_REQ_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[cfg(target_os = "windows")]
static HOTKEY_PENDING_REQ: std::sync::OnceLock<std::sync::Mutex<Option<HotkeyRebindReq>>> =
  std::sync::OnceLock::new();

#[cfg(target_os = "windows")]
pub fn update_global_quick_send_hotkey(raw: &str) -> Result<(), String> {
  let (mods, vk) = parse_win32_hotkey(raw).ok_or_else(|| format!("无效的快捷键组合: {raw}"))?;
  let packed = ((mods as u64) << 32) | (vk as u64);
  let tid = HOTKEY_THREAD_ID.load(Ordering::SeqCst);
  if tid == 0 {
    HOTKEY_PACKED.store(packed, Ordering::SeqCst);
    return Ok(());
  }
  let req_id = HOTKEY_REQ_SEQ.fetch_add(1, Ordering::SeqCst);
  let state = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(HOTKEY_REQ_PENDING));
  let (tx, rx) = std::sync::mpsc::channel::<bool>();
  let lock = HOTKEY_PENDING_REQ.get_or_init(|| std::sync::Mutex::new(None));
  if let Ok(mut guard) = lock.lock() {
    if let Some(old) = guard.take() {
      let _ = old.state.compare_exchange(
        HOTKEY_REQ_PENDING,
        HOTKEY_REQ_CANCELLED,
        Ordering::SeqCst,
        Ordering::SeqCst,
      );
    }
    *guard = Some(HotkeyRebindReq {
      id: req_id,
      mods,
      vk,
      state: std::sync::Arc::clone(&state),
      reply: tx,
    });
  }
  #[link(name = "user32")]
  extern "system" {
    fn PostThreadMessageW(id_thread: u32, msg: u32, wparam: usize, lparam: isize) -> i32;
  }
  const WM_APP_REBIND: u32 = 0x8001;
  let posted = unsafe { PostThreadMessageW(tid, WM_APP_REBIND, 0, 0) != 0 };
  if !posted {
    let _ = state.compare_exchange(
      HOTKEY_REQ_PENDING,
      HOTKEY_REQ_CANCELLED,
      Ordering::SeqCst,
      Ordering::SeqCst,
    );
    if let Ok(mut guard) = lock.lock() {
      if guard.as_ref().map(|r| r.id) == Some(req_id) {
        let _ = guard.take();
      }
    }
    return Err("热键线程暂不可用，请重试".into());
  }
  match rx.recv_timeout(std::time::Duration::from_millis(1200)) {
    Ok(true) => Ok(()),
    Ok(false) => Err(format!("全局快捷键 {raw} 已被系统或其他应用占用，已恢复原绑定")),
    Err(_) => {
      // Single atomic CAS arbitrates timeout vs commit: only one side can win.
      match state.compare_exchange(
        HOTKEY_REQ_PENDING,
        HOTKEY_REQ_CANCELLED,
        Ordering::SeqCst,
        Ordering::SeqCst,
      ) {
        Ok(_) => {
          if let Ok(mut guard) = lock.lock() {
            if guard.as_ref().map(|r| r.id) == Some(req_id) {
              let _ = guard.take();
            }
          }
          Err("等待系统热键注册超时，已保留原绑定".into())
        }
        Err(HOTKEY_REQ_COMMITTED) => Ok(()),
        Err(_) => Err("等待系统热键注册超时，已保留原绑定".into()),
      }
    }
  }
}

#[cfg(not(target_os = "windows"))]
pub fn update_global_quick_send_hotkey(_raw: &str) -> Result<(), String> {
  Ok(())
}

#[cfg(target_os = "windows")]
fn spawn_global_quick_send_hotkey(app: AppHandle) {
  #[repr(C)]
  struct Point {
    x: i32,
    y: i32,
  }
  #[repr(C)]
  struct Msg {
    hwnd: *mut std::ffi::c_void,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Point,
    lprivate: u32,
  }
  #[link(name = "user32")]
  extern "system" {
    fn RegisterHotKey(hwnd: *mut std::ffi::c_void, id: i32, fs_modifiers: u32, vk: u32) -> i32;
    fn UnregisterHotKey(hwnd: *mut std::ffi::c_void, id: i32) -> i32;
    fn GetMessageW(lp_msg: *mut Msg, hwnd: *mut std::ffi::c_void, min: u32, max: u32) -> i32;
    fn PeekMessageW(lp_msg: *mut Msg, hwnd: *mut std::ffi::c_void, min: u32, max: u32, remove: u32) -> i32;
  }
  #[link(name = "kernel32")]
  extern "system" {
    fn GetCurrentThreadId() -> u32;
  }
  const WM_HOTKEY: u32 = 0x0312;
  const WM_APP_REBIND: u32 = 0x8001;

  std::thread::spawn(move || unsafe {
    let mut msg = std::mem::zeroed::<Msg>();
    // Force Win32 to create this thread's message queue BEFORE publishing thread ID
    let _ = PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 0);
    let tid = GetCurrentThreadId();
    HOTKEY_THREAD_ID.store(tid, Ordering::SeqCst);
    let initial = HOTKEY_PACKED.load(Ordering::SeqCst);
    let (mut cur_mods, mut cur_vk) = if initial != 0 {
      ((initial >> 32) as u32, (initial & 0xFFFF_FFFF) as u32)
    } else {
      (0x4005, 0x4D)
    };
    let _ = RegisterHotKey(std::ptr::null_mut(), 1, cur_mods, cur_vk);
    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
      if msg.message == WM_APP_REBIND {
        let req_opt = HOTKEY_PENDING_REQ
          .get()
          .and_then(|lock| lock.lock().ok())
          .and_then(|mut guard| guard.take());
        let Some(req) = req_opt else {
          continue;
        };
        if req.state.load(Ordering::SeqCst) != HOTKEY_REQ_PENDING {
          continue;
        }
        let _ = UnregisterHotKey(std::ptr::null_mut(), 1);
        let ok = if req.vk != 0 {
          RegisterHotKey(std::ptr::null_mut(), 1, req.mods, req.vk) != 0
        } else {
          false
        };
        let committed = ok
          && req
            .state
            .compare_exchange(
              HOTKEY_REQ_PENDING,
              HOTKEY_REQ_COMMITTED,
              Ordering::SeqCst,
              Ordering::SeqCst,
            )
            .is_ok();
        if committed {
          cur_mods = req.mods;
          cur_vk = req.vk;
          let next_packed = ((cur_mods as u64) << 32) | (cur_vk as u64);
          HOTKEY_PACKED.store(next_packed, Ordering::SeqCst);
          let _ = req.reply.send(true);
        } else {
          if ok {
            let _ = UnregisterHotKey(std::ptr::null_mut(), 1);
          }
          let _ = RegisterHotKey(std::ptr::null_mut(), 1, cur_mods, cur_vk);
          if !ok {
            let _ = req.state.compare_exchange(
              HOTKEY_REQ_PENDING,
              HOTKEY_REQ_CANCELLED,
              Ordering::SeqCst,
              Ordering::SeqCst,
            );
            let _ = req.reply.send(false);
          }
        }
      } else if msg.message == WM_HOTKEY && msg.wparam == 1 {
        if let Some(win) = app.get_window("main") {
          let _ = win.unminimize();
          let _ = win.show();
          let _ = win.set_focus();
        }
        if let Some(wv) = app.get_webview("manager") {
          let _ = wv.eval("window.__museOpenQuickSend && window.__museOpenQuickSend();");
        }
      }
    }
  });
}

#[cfg(not(target_os = "windows"))]
fn spawn_global_quick_send_hotkey(_app: AppHandle) {}

#[cfg(target_os = "windows")]
static SINGLE_INSTANCE_MUTEX_HANDLE: std::sync::atomic::AtomicUsize =
  std::sync::atomic::AtomicUsize::new(0);

#[cfg(target_os = "windows")]
fn encode_wide_z(s: &str) -> Vec<u16> {
  s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Ensures only one Muse Switcher process runs per Windows user session.
/// If an existing instance is already running (foreground or hidden in tray),
/// signals it to restore & focus its main window and returns `false` so the
/// duplicate launch exits immediately without creating a second tray icon.
#[cfg(target_os = "windows")]
fn acquire_single_instance_or_wake_existing() -> bool {
  const ERROR_ALREADY_EXISTS: u32 = 183;
  const EVENT_MODIFY_STATE: u32 = 0x0002;
  const SW_RESTORE: i32 = 9;

  #[link(name = "kernel32")]
  extern "system" {
    fn CreateMutexW(
      lp_mutex_attributes: *const std::ffi::c_void,
      b_initial_owner: i32,
      lp_name: *const u16,
    ) -> *mut std::ffi::c_void;
    fn GetLastError() -> u32;
    fn OpenEventW(
      dw_desired_access: u32,
      b_inherit_handle: i32,
      lp_name: *const u16,
    ) -> *mut std::ffi::c_void;
    fn SetEvent(h_event: *mut std::ffi::c_void) -> i32;
    fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
  }

  #[link(name = "user32")]
  extern "system" {
    fn AllowSetForegroundWindow(dw_process_id: u32) -> i32;
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> *mut std::ffi::c_void;
    fn ShowWindow(h_wnd: *mut std::ffi::c_void, n_cmd_show: i32) -> i32;
    fn SetForegroundWindow(h_wnd: *mut std::ffi::c_void) -> i32;
  }

  let mutex_name = encode_wide_z("Local\\MuseSwitcherSingleInstanceMutex");
  let handle = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) };
  if handle.is_null() {
    // Fail-open if OS refuses mutex creation so app still launches
    return true;
  }
  let err = unsafe { GetLastError() };
  if err == ERROR_ALREADY_EXISTS {
    unsafe {
      // ASFW_ANY (0xFFFFFFFF): allow the running instance to foreground itself when woken
      let _ = AllowSetForegroundWindow(0xFFFF_FFFF);
    }
    let wake_name = encode_wide_z("Local\\MuseSwitcherSingleInstanceWake");
    let ev = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, wake_name.as_ptr()) };
    if !ev.is_null() {
      unsafe {
        let _ = SetEvent(ev);
        let _ = CloseHandle(ev);
      }
    } else {
      let title = encode_wide_z("Muse Switcher");
      let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
      if !hwnd.is_null() {
        unsafe {
          let _ = ShowWindow(hwnd, SW_RESTORE);
          let _ = SetForegroundWindow(hwnd);
        }
      }
    }
    unsafe {
      let _ = CloseHandle(handle);
    }
    return false;
  }
  SINGLE_INSTANCE_MUTEX_HANDLE.store(handle as usize, Ordering::SeqCst);
  true
}

#[cfg(not(target_os = "windows"))]
fn acquire_single_instance_or_wake_existing() -> bool {
  true
}

#[cfg(target_os = "windows")]
fn spawn_single_instance_wake_listener(app: AppHandle, mgr: Arc<AppManager>) {
  std::thread::spawn(move || {
    const INFINITE: u32 = 0xFFFF_FFFF;
    const WAIT_OBJECT_0: u32 = 0;

    #[link(name = "kernel32")]
    extern "system" {
      fn CreateEventW(
        lp_event_attributes: *const std::ffi::c_void,
        b_manual_reset: i32,
        b_initial_state: i32,
        lp_name: *const u16,
      ) -> *mut std::ffi::c_void;
      fn WaitForSingleObject(h_handle: *mut std::ffi::c_void, dw_milliseconds: u32) -> u32;
      fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
    }

    let wake_name = encode_wide_z("Local\\MuseSwitcherSingleInstanceWake");
    let ev = unsafe { CreateEventW(std::ptr::null(), 0, 0, wake_name.as_ptr()) };
    if ev.is_null() {
      return;
    }
    loop {
      let res = unsafe { WaitForSingleObject(ev, INFINITE) };
      if res != WAIT_OBJECT_0 {
        break;
      }
      if let Some(win) = app.get_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
      }
      let m = Arc::clone(&mgr);
      let a = app.clone();
      tauri::async_runtime::spawn(async move {
        m.recompute_bounds(&a).await;
        m.schedule_layout_watchdog(&a);
      });
    }
    unsafe {
      let _ = CloseHandle(ev);
    }
  });
}

#[cfg(not(target_os = "windows"))]
fn spawn_single_instance_wake_listener(_app: AppHandle, _mgr: Arc<AppManager>) {}
