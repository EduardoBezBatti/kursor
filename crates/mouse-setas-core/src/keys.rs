use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// Converts a human-readable key name (AHK-compatible) to a Win32 Virtual-Key code.
pub fn key_name_to_vk(name: &str) -> Option<u32> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Single ASCII letter or digit
    if trimmed.len() == 1 {
        let ch = trimmed.chars().next()?.to_ascii_uppercase();
        if ch.is_ascii_alphanumeric() {
            return Some(ch as u32);
        }
    }

    let lower = trimmed.to_ascii_lowercase();
    let vk = match lower.as_str() {
        "capslock" | "caps" => VK_CAPITAL.0 as u32,
        "up" => VK_UP.0 as u32,
        "down" => VK_DOWN.0 as u32,
        "left" => VK_LEFT.0 as u32,
        "right" => VK_RIGHT.0 as u32,
        "enter" | "return" => VK_RETURN.0 as u32,
        "space" => VK_SPACE.0 as u32,
        "backspace" | "bs" => VK_BACK.0 as u32,
        "tab" => VK_TAB.0 as u32,
        "esc" | "escape" => VK_ESCAPE.0 as u32,
        "pgup" | "pageup" => VK_PRIOR.0 as u32,
        "pgdn" | "pagedown" => VK_NEXT.0 as u32,
        "home" => VK_HOME.0 as u32,
        "end" => VK_END.0 as u32,
        "insert" | "ins" => VK_INSERT.0 as u32,
        "delete" | "del" => VK_DELETE.0 as u32,
        "lshift" => VK_LSHIFT.0 as u32,
        "rshift" => VK_RSHIFT.0 as u32,
        "shift" => VK_SHIFT.0 as u32,
        "lctrl" | "lcontrol" => VK_LCONTROL.0 as u32,
        "rctrl" | "rcontrol" => VK_RCONTROL.0 as u32,
        "ctrl" | "control" => VK_CONTROL.0 as u32,
        "lalt" | "lmenu" => VK_LMENU.0 as u32,
        "ralt" | "rmenu" => VK_RMENU.0 as u32,
        "alt" | "menu" => VK_MENU.0 as u32,
        "lwin" => VK_LWIN.0 as u32,
        "rwin" => VK_RWIN.0 as u32,
        "apps" => VK_APPS.0 as u32,
        "pause" => VK_PAUSE.0 as u32,
        "printscreen" | "prtsc" => VK_SNAPSHOT.0 as u32,
        "scrolllock" => VK_SCROLL.0 as u32,
        "numlock" => VK_NUMLOCK.0 as u32,
        "f1" => VK_F1.0 as u32,
        "f2" => VK_F2.0 as u32,
        "f3" => VK_F3.0 as u32,
        "f4" => VK_F4.0 as u32,
        "f5" => VK_F5.0 as u32,
        "f6" => VK_F6.0 as u32,
        "f7" => VK_F7.0 as u32,
        "f8" => VK_F8.0 as u32,
        "f9" => VK_F9.0 as u32,
        "f10" => VK_F10.0 as u32,
        "f11" => VK_F11.0 as u32,
        "f12" => VK_F12.0 as u32,
        "semicolon" | ";" => VK_OEM_1.0 as u32,
        "comma" | "," => VK_OEM_COMMA.0 as u32,
        "period" | "." => VK_OEM_PERIOD.0 as u32,
        "slash" | "/" => VK_OEM_2.0 as u32,
        "backslash" | "\\" => VK_OEM_5.0 as u32,
        "minus" | "-" => VK_OEM_MINUS.0 as u32,
        "equal" | "=" => VK_OEM_PLUS.0 as u32,
        "lbracket" | "[" => VK_OEM_4.0 as u32,
        "rbracket" | "]" => VK_OEM_6.0 as u32,
        "quote" | "'" => VK_OEM_7.0 as u32,
        "grave" | "`" => VK_OEM_3.0 as u32,
        _ => return None,
    };
    Some(vk)
}

/// Converts a Win32 Virtual-Key code to a human-readable key name.
pub fn vk_to_key_name(vk: u32) -> Option<String> {
    if (b'A' as u32..=b'Z' as u32).contains(&vk) || (b'0' as u32..=b'9' as u32).contains(&vk) {
        return Some((vk as u8 as char).to_string());
    }

    let name = match VIRTUAL_KEY(vk as u16) {
        VK_CAPITAL => "CapsLock",
        VK_UP => "Up",
        VK_DOWN => "Down",
        VK_LEFT => "Left",
        VK_RIGHT => "Right",
        VK_RETURN => "Enter",
        VK_SPACE => "Space",
        VK_BACK => "Backspace",
        VK_TAB => "Tab",
        VK_ESCAPE => "Escape",
        VK_PRIOR => "PgUp",
        VK_NEXT => "PgDn",
        VK_HOME => "Home",
        VK_END => "End",
        VK_INSERT => "Insert",
        VK_DELETE => "Delete",
        VK_LSHIFT | VK_SHIFT => "LShift",
        VK_RSHIFT => "RShift",
        VK_LCONTROL | VK_CONTROL => "LCtrl",
        VK_RCONTROL => "RCtrl",
        VK_LMENU | VK_MENU => "LAlt",
        VK_RMENU => "RAlt",
        VK_LWIN => "LWin",
        VK_RWIN => "RWin",
        VK_APPS => "Apps",
        VK_PAUSE => "Pause",
        VK_SNAPSHOT => "PrintScreen",
        VK_SCROLL => "ScrollLock",
        VK_NUMLOCK => "NumLock",
        VK_F1 => "F1",
        VK_F2 => "F2",
        VK_F3 => "F3",
        VK_F4 => "F4",
        VK_F5 => "F5",
        VK_F6 => "F6",
        VK_F7 => "F7",
        VK_F8 => "F8",
        VK_F9 => "F9",
        VK_F10 => "F10",
        VK_F11 => "F11",
        VK_F12 => "F12",
        VK_OEM_1 => ";",
        VK_OEM_COMMA => ",",
        VK_OEM_PERIOD => ".",
        VK_OEM_2 => "/",
        VK_OEM_5 => "\\",
        VK_OEM_MINUS => "-",
        VK_OEM_PLUS => "=",
        VK_OEM_4 => "[",
        VK_OEM_6 => "]",
        VK_OEM_7 => "'",
        VK_OEM_3 => "`",
        _ => return None,
    };
    Some(name.to_string())
}
