use mouse_setas_core::{EngineHandle, EngineStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    FrameRect, InvalidateRect, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_SINGLELINE, DT_VCENTER,
    FW_BOLD, HBRUSH, OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, KillTimer, PostMessageW,
    RegisterClassW, SetTimer, SetWindowPos, ShowWindow, SystemParametersInfoW, TranslateMessage,
    HWND_TOPMOST, MSG, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_CLOSE, WM_DESTROY, WM_PAINT, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const TIMER_ID: usize = 1;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub struct BadgeHandle {
    shutdown: Arc<AtomicBool>,
    hwnd_raw: Arc<std::sync::atomic::AtomicIsize>,
    thread: Option<JoinHandle<()>>,
}

impl BadgeHandle {
    pub fn start(engine: Arc<EngineHandle>) -> Self {
        let shutdown = Arc::new(AtomicBool::new(false));
        let hwnd_raw = Arc::new(std::sync::atomic::AtomicIsize::new(0));

        let sd = shutdown.clone();
        let hr = hwnd_raw.clone();

        let thread = thread::spawn(move || {
            run_badge_window(engine, sd, hr);
        });

        Self {
            shutdown,
            hwnd_raw,
            thread: Some(thread),
        }
    }

    pub fn shutdown(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let raw = self.hwnd_raw.load(Ordering::SeqCst);
        if raw != 0 {
            unsafe {
                let _ = PostMessageW(HWND(raw as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for BadgeHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

struct BadgeState {
    engine: Arc<EngineHandle>,
    shutdown: Arc<AtomicBool>,
    last_status: EngineStatus,
    visible: bool,
    bg_brush: HBRUSH,
    border_brush: HBRUSH,
}

fn run_badge_window(
    engine: Arc<EngineHandle>,
    shutdown: Arc<AtomicBool>,
    hwnd_raw: Arc<std::sync::atomic::AtomicIsize>,
) {
    unsafe {
        let hinstance: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = to_wide("MouseSetasBadgeClass");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(badge_wnd_proc),
            hInstance: hinstance,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let ex_style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
        let state = Box::new(BadgeState {
            engine,
            shutdown,
            last_status: EngineStatus::default(),
            visible: false,
            bg_brush: CreateSolidBrush(COLORREF(0x001E1E1E)),
            border_brush: CreateSolidBrush(COLORREF(0x004A3C34)),
        });
        let state_ptr = Box::into_raw(state);

        let title = to_wide("MOUSE");
        let hwnd = CreateWindowExW(
            ex_style,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            115,
            26,
            None,
            None,
            hinstance,
            Some(state_ptr as *const _),
        );

        if let Ok(hwnd) = hwnd {
            hwnd_raw.store(hwnd.0 as isize, Ordering::SeqCst);
            SetTimer(hwnd, TIMER_ID, 40, None);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        } else {
            drop(Box::from_raw(state_ptr));
        }
    }
}

unsafe extern "system" fn badge_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, CREATESTRUCTW, GWLP_USERDATA, WM_CREATE,
    };

    if msg == WM_CREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return LRESULT(0);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BadgeState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_TIMER if wparam.0 == TIMER_ID => {
            if state.shutdown.load(Ordering::Relaxed) {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                return LRESULT(0);
            }
            let st = state.engine.status();
            let should_show = st.show_badge && st.mouse_active;

            if should_show {
                let changed_label = st.is_dragging != state.last_status.is_dragging;
                if !state.visible || changed_label {
                    let mut work = RECT::default();
                    let _ = SystemParametersInfoW(
                        SPI_GETWORKAREA,
                        0,
                        Some(&mut work as *mut _ as *mut _),
                        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                    );
                    let w = if st.is_dragging { 128 } else { 96 };
                    let h = 26;
                    let x = work.right - w - 12;
                    let y = work.bottom - h - 10;
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        x,
                        y,
                        w,
                        h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                    let _ = InvalidateRect(hwnd, None, true);
                    state.visible = true;
                }
            } else if state.visible {
                let _ = ShowWindow(hwnd, SW_HIDE);
                state.visible = false;
            }
            state.last_status = st;
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
            FillRect(hdc, &rc, state.bg_brush);
            FrameRect(hdc, &rc, state.border_brush);

            let face = to_wide("Segoe UI");
            let font = CreateFontW(
                -13,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                DEFAULT_PITCH.0 as u32,
                PCWSTR(face.as_ptr()),
            );
            let old_font = SelectObject(hdc, font);
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(0x0088FF00)); // BGR for #00FF88

            let text = if state.last_status.is_dragging {
                "MOUSE (DRAG)"
            } else {
                "MOUSE"
            };
            let mut wide = to_wide(text);
            DrawTextW(
                hdc,
                &mut wide[..text.encode_utf16().count()],
                &mut rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );

            SelectObject(hdc, old_font);
            let _ = DeleteObject(font);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = KillTimer(hwnd, TIMER_ID);
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = DeleteObject(state.bg_brush);
            let _ = DeleteObject(state.border_brush);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
