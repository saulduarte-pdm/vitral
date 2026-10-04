//! Fenêtres de veille : une par écran, ou l'enfant d'aperçu.
//!
//! Plein écran : topmost, hors barre des tâches, jusqu'à la souris ou le
//! clavier. Aperçu : enfant du HWND reçu, sans quitter au mouvement.

use std::sync::atomic::{AtomicI32, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, FillRect, GetStockObject, BLACK_BRUSH, HBRUSH, PAINTSTRUCT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, IsWindow, PostQuitMessage, RegisterClassW, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, ShowCursor, TranslateMessage, CREATESTRUCTW, GWLP_USERDATA,
    HWND_TOPMOST, MSG, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, WINDOW_EX_STYLE, WM_CLOSE,
    WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_NCCREATE, WM_PAINT, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WNDCLASSW, WS_CHILD,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use super::paint::{self, LoadedImage};

const CLASS_NAME: PCWSTR = w!("VitralScreensaver");
/// En dessous, le bruit du capteur ne sort pas de la veille.
const MOVE_THRESHOLD_PX: i32 = 8;

static ORIGIN_X: AtomicI32 = AtomicI32::new(0);
static ORIGIN_Y: AtomicI32 = AtomicI32::new(0);

struct WindowState {
    image: Option<LoadedImage>,
    fullscreen: bool,
}

pub(crate) struct Cover {
    pub rect: RECT,
    pub image: Option<LoadedImage>,
}

/// Consomme les couvertures : chaque image appartient à sa fenêtre.
pub(crate) fn take_fullscreen(mut covers: Vec<Cover>) {
    let _cursor = HiddenCursor::hide();
    remember_origin();
    if !register_class() {
        return;
    }
    let mut hwnds = Vec::new();
    for cover in covers.drain(..) {
        if let Some(hwnd) = create_one(cover, None, true) {
            hwnds.push(hwnd);
        }
    }
    if hwnds.is_empty() {
        return;
    }
    if let Some(first) = hwnds.first().copied() {
        unsafe {
            let _ = SetForegroundWindow(first);
            let _ = SetWindowPos(
                first,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE,
            );
        }
    }
    message_loop();
    destroy_all(&hwnds);
}

pub(crate) fn take_preview(parent: isize, image: LoadedImage) {
    let parent = HWND(parent as *mut core::ffi::c_void);
    if parent.0.is_null() || unsafe { !IsWindow(parent).as_bool() } {
        return;
    }
    let mut rect = RECT::default();
    if unsafe { GetClientRect(parent, &mut rect).is_err() } {
        return;
    }
    if !register_class() {
        return;
    }
    let cover = Cover {
        rect: RECT {
            left: 0,
            top: 0,
            right: rect.right - rect.left,
            bottom: rect.bottom - rect.top,
        },
        image: Some(image),
    };
    let Some(hwnd) = create_one(cover, Some(parent), false) else {
        return;
    };
    message_loop();
    destroy_all(&[hwnd]);
}

fn create_one(cover: Cover, parent: Option<HWND>, fullscreen: bool) -> Option<HWND> {
    let w = cover.rect.right - cover.rect.left;
    let h = cover.rect.bottom - cover.rect.top;
    if w <= 0 || h <= 0 {
        return None;
    }
    let (x, y) = if fullscreen {
        (cover.rect.left, cover.rect.top)
    } else {
        (0, 0)
    };
    let state = Box::new(WindowState {
        image: cover.image,
        fullscreen,
    });
    let state_ptr = Box::into_raw(state);
    let ex = if fullscreen {
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW
    } else {
        WINDOW_EX_STYLE::default()
    };
    let style = if fullscreen {
        WS_POPUP | WS_VISIBLE
    } else {
        WS_CHILD | WS_VISIBLE
    };
    let created = unsafe {
        CreateWindowExW(
            ex,
            CLASS_NAME,
            PCWSTR::null(),
            style,
            x,
            y,
            w,
            h,
            parent.unwrap_or_default(),
            None,
            None,
            Some(state_ptr.cast()),
        )
    };
    match created {
        Ok(hwnd) => Some(hwnd),
        Err(_) => {
            drop(unsafe { Box::from_raw(state_ptr) });
            None
        }
    }
}

fn register_class() -> bool {
    let black = HBRUSH(unsafe { GetStockObject(BLACK_BRUSH) }.0);
    let class = WNDCLASSW {
        lpfnWndProc: Some(wnd_proc),
        hbrBackground: black,
        lpszClassName: CLASS_NAME,
        ..Default::default()
    };
    let atom = unsafe { RegisterClassW(&class) };
    if atom == 0 {
        let err = windows::core::Error::from_win32();
        return err.code().0 == 0x80070582u32 as i32;
    }
    true
}

fn message_loop() {
    let mut msg = MSG::default();
    loop {
        let res = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if res.0 <= 0 {
            break;
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn destroy_all(hwnds: &[HWND]) {
    for hwnd in hwnds {
        unsafe {
            let _ = DestroyWindow(*hwnd);
        }
    }
}

fn remember_origin() {
    let mut pt = POINT::default();
    if unsafe { GetCursorPos(&mut pt).is_ok() } {
        ORIGIN_X.store(pt.x, Ordering::Relaxed);
        ORIGIN_Y.store(pt.y, Ordering::Relaxed);
    }
}

fn pointer_moved() -> bool {
    let mut pt = POINT::default();
    if unsafe { GetCursorPos(&mut pt).is_err() } {
        return false;
    }
    let dx = (pt.x - ORIGIN_X.load(Ordering::Relaxed)).abs();
    let dy = (pt.y - ORIGIN_Y.load(Ordering::Relaxed)).abs();
    dx > MOVE_THRESHOLD_PX || dy > MOVE_THRESHOLD_PX
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCCREATE => {
            let cs = lparam.0 as *const CREATESTRUCTW;
            if !cs.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            paint_window(hwnd);
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN | WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN
        | WM_MOUSEWHEEL | WM_CLOSE => {
            if state(hwnd).is_some_and(|s| s.fullscreen) {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if state(hwnd).is_some_and(|s| s.fullscreen) && pointer_moved() {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let preview = state(hwnd).is_some_and(|s| !s.fullscreen);
            release_state(hwnd);
            if preview {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn state(hwnd: HWND) -> Option<&'static WindowState> {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const WindowState;
    if ptr.is_null() {
        None
    } else {
        Some(unsafe { &*ptr })
    }
}

fn release_state(hwnd: HWND) {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut WindowState;
    if ptr.is_null() {
        return;
    }
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Box::from_raw(ptr));
    }
}

fn paint_window(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let mut rect = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rect);
        let brush = HBRUSH(GetStockObject(BLACK_BRUSH).0);
        FillRect(hdc, &rect, brush);
        if let Some(state) = state(hwnd) {
            if let Some(image) = &state.image {
                paint::draw_fitted(hdc, image, rect.right - rect.left, rect.bottom - rect.top);
            }
        }
        let _ = EndPaint(hwnd, &ps);
    }
}

struct HiddenCursor;

impl HiddenCursor {
    fn hide() -> Self {
        unsafe {
            ShowCursor(false);
        }
        Self
    }
}

impl Drop for HiddenCursor {
    fn drop(&mut self) {
        unsafe {
            ShowCursor(true);
        }
    }
}
