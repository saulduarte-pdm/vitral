//! Stub temporaire -- sera complete a la tache 4.
use windows::Win32::Foundation::HWND;

pub fn create_host(_monitor_rect: windows::Win32::Foundation::RECT) -> windows::core::Result<HWND> {
    Err(windows::core::Error::from_hresult(windows::core::HRESULT(
        0x80004001u32 as i32,
    )))
}

pub fn destroy_host(_hwnd: HWND) {}
