use crate::config::{eval_curve, AppConfig, SpeedMode};
use crate::input::{
    center_on_monitor, click_left, click_right, is_alt_down, is_ctrl_down, is_shift_down,
    mouse_left_down, mouse_left_up, move_mouse_rel, scroll_horizontal, scroll_vertical,
    toggle_capslock_os, turn_off_capslock_if_on,
};
use crate::keys::key_name_to_vk;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_CAPITAL, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_MENU, VK_RCONTROL, VK_RMENU,
    VK_RSHIFT, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EngineStatus {
    pub mouse_active: bool,
    pub mouse_locked: bool,
    pub is_dragging: bool,
    pub show_badge: bool,
}

#[derive(Clone)]
struct CompiledConfig {
    raw: AppConfig,
    main_key_vk: Option<u32>,
    left_click_vk: Option<u32>,
    left_click_alt_vk: Option<u32>,
    right_click_vk: Option<u32>,
    scroll_up_vk: Option<u32>,
    scroll_down_vk: Option<u32>,
    caps_toggle_vk: Option<u32>,
    drag_toggle_vk: Option<u32>,
    scroll_left_vk: Option<u32>,
    scroll_right_vk: Option<u32>,
    unlock_vk: Option<u32>,
    move_up_vk: Option<u32>,
    move_down_vk: Option<u32>,
    move_left_vk: Option<u32>,
    move_right_vk: Option<u32>,
}

impl CompiledConfig {
    fn from_app(cfg: AppConfig) -> Self {
        Self {
            main_key_vk: key_name_to_vk(&cfg.binds.main_key),
            left_click_vk: cfg.binds.left_click.as_deref().and_then(key_name_to_vk),
            left_click_alt_vk: cfg.binds.left_click_alt.as_deref().and_then(key_name_to_vk),
            right_click_vk: cfg.binds.right_click.as_deref().and_then(key_name_to_vk),
            scroll_up_vk: cfg.binds.scroll_up.as_deref().and_then(key_name_to_vk),
            scroll_down_vk: cfg.binds.scroll_down.as_deref().and_then(key_name_to_vk),
            caps_toggle_vk: cfg.binds.caps_toggle.as_deref().and_then(key_name_to_vk),
            drag_toggle_vk: cfg.binds.drag_toggle.as_deref().and_then(key_name_to_vk),
            scroll_left_vk: cfg.binds.scroll_left.as_deref().and_then(key_name_to_vk),
            scroll_right_vk: cfg.binds.scroll_right.as_deref().and_then(key_name_to_vk),
            unlock_vk: cfg.binds.unlock.as_deref().and_then(key_name_to_vk),
            move_up_vk: key_name_to_vk(&cfg.binds.move_up),
            move_down_vk: key_name_to_vk(&cfg.binds.move_down),
            move_left_vk: key_name_to_vk(&cfg.binds.move_left),
            move_right_vk: key_name_to_vk(&cfg.binds.move_right),
            raw: cfg,
        }
    }
}

#[inline]
fn vk_matches(target: Option<u32>, vk: u32) -> bool {
    let Some(t) = target else {
        return false;
    };
    if t == vk {
        return true;
    }
    if t == VK_SHIFT.0 as u32 {
        return vk == VK_LSHIFT.0 as u32 || vk == VK_RSHIFT.0 as u32;
    }
    if t == VK_CONTROL.0 as u32 {
        return vk == VK_LCONTROL.0 as u32 || vk == VK_RCONTROL.0 as u32;
    }
    if t == VK_MENU.0 as u32 {
        return vk == VK_LMENU.0 as u32 || vk == VK_RMENU.0 as u32;
    }
    false
}

struct RuntimeState {
    is_main_key_down: bool,
    mouse_locked: bool,
    is_dragging: bool,
    last_tap: Option<Instant>,
    grad_running: bool,
    grad_start: Instant,
    held_left: bool,
    held_right: bool,
    held_up: bool,
    held_down: bool,
    suppressed_vks: [bool; 256],
    paused_for_capture: bool,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            is_main_key_down: false,
            mouse_locked: false,
            is_dragging: false,
            last_tap: None,
            grad_running: false,
            grad_start: Instant::now(),
            held_left: false,
            held_right: false,
            held_up: false,
            held_down: false,
            suppressed_vks: [false; 256],
            paused_for_capture: false,
        }
    }
}

impl RuntimeState {
    fn is_mouse_mode_active(&self) -> bool {
        !self.paused_for_capture && (self.is_main_key_down || self.mouse_locked)
    }

    fn clear_held_dirs(&mut self) {
        self.held_left = false;
        self.held_right = false;
        self.held_up = false;
        self.held_down = false;
        self.grad_running = false;
    }
}

struct EngineShared {
    config: RwLock<CompiledConfig>,
    state: Mutex<RuntimeState>,
    shutdown: AtomicBool,
    hook_thread_id: AtomicU32,
}

static ENGINE_GLOBAL: OnceLock<Arc<EngineShared>> = OnceLock::new();

pub struct EngineHandle {
    shared: Arc<EngineShared>,
    hook_thread: Option<JoinHandle<()>>,
    gradual_thread: Option<JoinHandle<()>>,
}

impl EngineHandle {
    pub fn start(config: AppConfig) -> Self {
        let compiled = CompiledConfig::from_app(config);
        if compiled.main_key_vk == Some(VK_CAPITAL.0 as u32) {
            turn_off_capslock_if_on();
        }

        let shared = ENGINE_GLOBAL
            .get_or_init(|| {
                Arc::new(EngineShared {
                    config: RwLock::new(compiled.clone()),
                    state: Mutex::new(RuntimeState::default()),
                    shutdown: AtomicBool::new(false),
                    hook_thread_id: AtomicU32::new(0),
                })
            })
            .clone();

        {
            let mut w = shared.config.write().unwrap();
            *w = compiled;
        }
        shared.shutdown.store(false, Ordering::SeqCst);

        let shared_hook = shared.clone();
        let hook_thread = thread::spawn(move || unsafe {
            let tid = GetCurrentThreadId();
            shared_hook.hook_thread_id.store(tid, Ordering::SeqCst);

            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), None, 0);

            if let Ok(hhook) = hook {
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let _ = UnhookWindowsHookEx(hhook);
            }
        });

        let shared_grad = shared.clone();
        let gradual_thread = thread::spawn(move || {
            gradual_loop(&shared_grad);
        });

        Self {
            shared,
            hook_thread: Some(hook_thread),
            gradual_thread: Some(gradual_thread),
        }
    }

    pub fn update_config(&self, new_config: AppConfig) {
        let compiled = CompiledConfig::from_app(new_config);
        if compiled.main_key_vk == Some(VK_CAPITAL.0 as u32) {
            turn_off_capslock_if_on();
        }
        {
            let mut st = self.shared.state.lock().unwrap();
            st.clear_held_dirs();
            st.suppressed_vks.fill(false);
            if st.is_dragging {
                st.is_dragging = false;
                mouse_left_up();
            }
            st.mouse_locked = false;
            st.is_main_key_down = false;
        }
        let mut w = self.shared.config.write().unwrap();
        *w = compiled;
    }

    pub fn set_paused_for_capture(&self, paused: bool) {
        let mut st = self.shared.state.lock().unwrap();
        st.paused_for_capture = paused;
        if paused {
            st.clear_held_dirs();
        }
    }

    pub fn status(&self) -> EngineStatus {
        let st = self.shared.state.lock().unwrap();
        let cfg = self.shared.config.read().unwrap();
        EngineStatus {
            mouse_active: st.is_mouse_mode_active(),
            mouse_locked: st.mouse_locked,
            is_dragging: st.is_dragging,
            show_badge: cfg.raw.show_badge,
        }
    }

    pub fn shutdown(&self) {
        if self.shared.shutdown.swap(true, Ordering::SeqCst) {
            return;
        }
        {
            let mut st = self.shared.state.lock().unwrap();
            if st.is_dragging {
                st.is_dragging = false;
                mouse_left_up();
            }
            st.clear_held_dirs();
        }
        let tid = self.shared.hook_thread_id.load(Ordering::SeqCst);
        if tid != 0 {
            unsafe {
                let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        self.shutdown();
        if let Some(h) = self.hook_thread.take() {
            let _ = h.join();
        }
        if let Some(h) = self.gradual_thread.take() {
            let _ = h.join();
        }
    }
}

fn gradual_loop(shared: &EngineShared) {
    let tick = Duration::from_millis(16);
    while !shared.shutdown.load(Ordering::Relaxed) {
        spin_sleep::sleep(tick);

        let (running, active, grad_start, l, r, u, d) = {
            let mut st = shared.state.lock().unwrap();
            if !st.grad_running {
                continue;
            }
            if !st.is_mouse_mode_active() {
                st.clear_held_dirs();
                continue;
            }
            let dirs = (st.held_left, st.held_right, st.held_up, st.held_down);
            if !dirs.0 && !dirs.1 && !dirs.2 && !dirs.3 {
                st.grad_running = false;
                continue;
            }
            (true, true, st.grad_start, dirs.0, dirs.1, dirs.2, dirs.3)
        };

        if !running || !active {
            continue;
        }

        let dx = (r as i32) - (l as i32);
        let dy = (d as i32) - (u as i32);
        if dx == 0 && dy == 0 {
            continue;
        }

        let cfg = shared.config.read().unwrap();
        let elapsed_ms = grad_start.elapsed().as_secs_f64() * 1000.0;
        let ramp_ms = (cfg.raw.gradual.ramp_ms.max(1)) as f64;
        let t = (elapsed_ms / ramp_ms).min(1.0);
        let step = eval_curve(t, &cfg.raw.gradual).round() as i32;
        move_mouse_rel(dx * step, dy * step);
    }
}

unsafe extern "system" fn low_level_keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    let kbd = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    if (kbd.flags.0 & LLKHF_INJECTED.0) != 0 {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    let msg = wparam.0 as u32;
    let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
    if !is_down && !is_up {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    let Some(shared) = ENGINE_GLOBAL.get() else {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    };

    let vk = kbd.vkCode;
    let vk_idx = (vk as usize).min(255);
    let cfg = shared.config.read().unwrap();

    // Always release held direction flags on key-up so keys can never stick
    if is_up {
        let mut st = shared.state.lock().unwrap();
        if vk_matches(cfg.move_left_vk, vk) {
            st.held_left = false;
        }
        if vk_matches(cfg.move_right_vk, vk) {
            st.held_right = false;
        }
        if vk_matches(cfg.move_up_vk, vk) {
            st.held_up = false;
        }
        if vk_matches(cfg.move_down_vk, vk) {
            st.held_down = false;
        }
    }

    // Check pause for key capture
    {
        let st = shared.state.lock().unwrap();
        if st.paused_for_capture {
            return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
        }
    }

    // 1. Main Key handling (hold + double tap <= 300ms to lock)
    if vk_matches(cfg.main_key_vk, vk) {
        let mut st = shared.state.lock().unwrap();
        if is_down {
            if !st.is_main_key_down {
                st.is_main_key_down = true;
                let now = Instant::now();
                if let Some(prev) = st.last_tap {
                    if now.duration_since(prev) <= Duration::from_millis(300) {
                        st.mouse_locked = !st.mouse_locked;
                        st.last_tap = None;
                    } else {
                        st.last_tap = Some(now);
                    }
                } else {
                    st.last_tap = Some(now);
                }
            }
            st.suppressed_vks[vk_idx] = true;
        } else if is_up {
            st.is_main_key_down = false;
            st.suppressed_vks[vk_idx] = false;
            if !st.mouse_locked {
                st.clear_held_dirs();
            }
        }
        return LRESULT(1);
    }

    // If this key-up belongs to a key we previously suppressed on key-down, suppress the key-up too
    if is_up {
        let mut st = shared.state.lock().unwrap();
        if st.suppressed_vks[vk_idx] {
            st.suppressed_vks[vk_idx] = false;
            return LRESULT(1);
        }
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    // 2. Active mouse-mode hotkeys (is_down == true from here on)
    let (active, is_repeat) = {
        let st = shared.state.lock().unwrap();
        (st.is_mouse_mode_active(), st.suppressed_vks[vk_idx])
    };
    if !active {
        return CallNextHookEx(HHOOK::default(), code, wparam, lparam);
    }

    // Helper to mark suppressed
    let mark_suppressed = || {
        let mut st = shared.state.lock().unwrap();
        st.suppressed_vks[vk_idx] = true;
    };

    // Movement keys (and Alt+Up/Down for scroll)
    let move_dir = if vk_matches(cfg.move_left_vk, vk) {
        Some((-1, 0, false, false))
    } else if vk_matches(cfg.move_right_vk, vk) {
        Some((1, 0, false, false))
    } else if vk_matches(cfg.move_up_vk, vk) {
        Some((0, -1, true, false))
    } else if vk_matches(cfg.move_down_vk, vk) {
        Some((0, 1, false, true))
    } else {
        None
    };

    if let Some((dx, dy, is_up_key, is_down_key)) = move_dir {
        mark_suppressed();
        if (is_up_key || is_down_key) && is_alt_down() {
            scroll_vertical(is_up_key);
        } else if cfg.raw.speed_mode == SpeedMode::Gradual {
            let mut st = shared.state.lock().unwrap();
            if dx < 0 {
                st.held_left = true;
            }
            if dx > 0 {
                st.held_right = true;
            }
            if dy < 0 {
                st.held_up = true;
            }
            if dy > 0 {
                st.held_down = true;
            }
            if !st.grad_running {
                st.grad_start = Instant::now();
                st.grad_running = true;
            }
        } else {
            let step = if is_shift_down() {
                cfg.raw.speed_slow
            } else if is_ctrl_down() {
                cfg.raw.speed_fast
            } else {
                cfg.raw.speed_normal
            };
            move_mouse_rel(dx * step, dy * step);
        }
        return LRESULT(1);
    }

    // Left click / alt
    if vk_matches(cfg.left_click_vk, vk) || vk_matches(cfg.left_click_alt_vk, vk) {
        mark_suppressed();
        if !is_repeat {
            click_left();
        }
        return LRESULT(1);
    }

    // Right click
    if vk_matches(cfg.right_click_vk, vk) {
        mark_suppressed();
        if !is_repeat {
            click_right();
        }
        return LRESULT(1);
    }

    // Scroll Up / Down / Left / Right (allow repeat on hold)
    if vk_matches(cfg.scroll_up_vk, vk) {
        mark_suppressed();
        scroll_vertical(true);
        return LRESULT(1);
    }
    if vk_matches(cfg.scroll_down_vk, vk) {
        mark_suppressed();
        scroll_vertical(false);
        return LRESULT(1);
    }
    if vk_matches(cfg.scroll_left_vk, vk) {
        mark_suppressed();
        scroll_horizontal(false);
        return LRESULT(1);
    }
    if vk_matches(cfg.scroll_right_vk, vk) {
        mark_suppressed();
        scroll_horizontal(true);
        return LRESULT(1);
    }

    // CapsLock toggle
    if vk_matches(cfg.caps_toggle_vk, vk) {
        mark_suppressed();
        if !is_repeat {
            toggle_capslock_os();
        }
        return LRESULT(1);
    }

    // Drag toggle
    if vk_matches(cfg.drag_toggle_vk, vk) {
        mark_suppressed();
        if !is_repeat {
            let mut st = shared.state.lock().unwrap();
            st.is_dragging = !st.is_dragging;
            let dragging = st.is_dragging;
            drop(st);
            if dragging {
                mouse_left_down();
            } else {
                mouse_left_up();
            }
        }
        return LRESULT(1);
    }

    // Unlock
    if vk_matches(cfg.unlock_vk, vk) {
        mark_suppressed();
        if !is_repeat {
            let mut st = shared.state.lock().unwrap();
            if st.is_dragging {
                st.is_dragging = false;
                mouse_left_up();
            }
            st.mouse_locked = false;
            st.clear_held_dirs();
        }
        return LRESULT(1);
    }

    // Monitor centering 1..9
    if (b'1' as u32..=b'9' as u32).contains(&vk) {
        mark_suppressed();
        if !is_repeat {
            let n = (vk - b'0' as u32) as usize;
            center_on_monitor(n);
        }
        return LRESULT(1);
    }

    CallNextHookEx(HHOOK::default(), code, wparam, lparam)
}
