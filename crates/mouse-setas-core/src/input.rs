use std::mem::size_of;
use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE,
    KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT,
    VIRTUAL_KEY, VK_CAPITAL, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::SetCursorPos;

fn send_mouse(flags: windows::Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: u32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        SendInput(&[input], size_of::<INPUT>() as i32);
    }
}

pub fn move_mouse_rel(dx: i32, dy: i32) {
    if dx == 0 && dy == 0 {
        return;
    }
    send_mouse(MOUSEEVENTF_MOVE, dx, dy, 0);
}

pub fn click_left() {
    send_mouse(MOUSEEVENTF_LEFTDOWN, 0, 0, 0);
    std::thread::sleep(std::time::Duration::from_millis(8));
    send_mouse(MOUSEEVENTF_LEFTUP, 0, 0, 0);
}

pub fn mouse_left_down() {
    send_mouse(MOUSEEVENTF_LEFTDOWN, 0, 0, 0);
}

pub fn mouse_left_up() {
    send_mouse(MOUSEEVENTF_LEFTUP, 0, 0, 0);
}

pub fn click_right() {
    send_mouse(MOUSEEVENTF_RIGHTDOWN, 0, 0, 0);
    send_mouse(MOUSEEVENTF_RIGHTUP, 0, 0, 0);
}

pub fn scroll_vertical(up: bool) {
    let delta: i32 = if up { 120 } else { -120 };
    send_mouse(MOUSEEVENTF_WHEEL, 0, 0, delta as u32);
}

pub fn scroll_horizontal(right: bool) {
    let delta: i32 = if right { 120 } else { -120 };
    send_mouse(MOUSEEVENTF_HWHEEL, 0, 0, delta as u32);
}

pub fn toggle_capslock_os() {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CAPITAL,
                    wScan: 0,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CAPITAL,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

pub fn turn_off_capslock_if_on() {
    let toggled = unsafe { GetKeyState(VK_CAPITAL.0 as i32) & 0x0001 } != 0;
    if toggled {
        toggle_capslock_os();
    }
}

pub fn is_shift_down() -> bool {
    unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) < 0 }
}

pub fn is_ctrl_down() -> bool {
    unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 }
}

pub fn is_alt_down() -> bool {
    unsafe { GetAsyncKeyState(VK_MENU.0 as i32) < 0 }
}

pub fn is_vk_down(vk: u32) -> bool {
    unsafe { GetAsyncKeyState(VIRTUAL_KEY(vk as u16).0 as i32) < 0 }
}

/// Polls for any currently pressed keyboard key and returns its friendly name.
pub fn poll_any_key_down() -> Option<String> {
    for vk in 0x08u32..=0xDFu32 {
        // Skip generic shift/ctrl/alt (0x10..=0x12); prefer L/R variants (0xA0..=0xA5)
        if matches!(vk, 0x10..=0x12) {
            continue;
        }
        if is_vk_down(vk) {
            if let Some(name) = crate::keys::vk_to_key_name(vk) {
                return Some(name);
            }
        }
    }
    None
}

struct MonitorEntry {
    name: String,
    rect: RECT,
}

unsafe extern "system" fn enum_monitors_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _lprect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<MonitorEntry>);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmonitor, &mut info as *mut _ as *mut _).as_bool() {
        let len = info
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(info.szDevice.len());
        let name = String::from_utf16_lossy(&info.szDevice[..len]);
        list.push(MonitorEntry {
            name,
            rect: info.monitorInfo.rcMonitor,
        });
    }
    BOOL(1)
}

/// Centers the cursor on monitor `n` (1-based, matching `\\.\DISPLAY{n}` or fallback index).
pub fn center_on_monitor(n: usize) {
    if n == 0 {
        return;
    }
    let mut monitors: Vec<MonitorEntry> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(enum_monitors_proc),
            LPARAM(&mut monitors as *mut _ as isize),
        );
    }

    let target_name = format!(r"\\.\DISPLAY{}", n);
    let found = monitors
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(&target_name))
        .or_else(|| monitors.get(n - 1));

    if let Some(m) = found {
        let x = m.rect.left + (m.rect.right - m.rect.left) / 2;
        let y = m.rect.top + (m.rect.bottom - m.rect.top) / 2;
        unsafe {
            let _ = SetCursorPos(x, y);
        }
    }
}
