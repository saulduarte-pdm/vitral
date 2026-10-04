//! Windows peint le fichier. Ce module ne lit aucun octet d'image.
//!
//! GDI+ reçoit le chemin et dessine dans le contexte de la fenêtre, comme
//! le shell reçoit un chemin pour la pose. Pas de tampon de pixels en Rust,
//! pas de miniature, pas de copie sur disque. L'image est chargée une fois,
//! avant la boucle de messages.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Graphics::Gdi::HDC;

#[repr(C)]
struct GdiplusStartupInput {
    version: u32,
    callback: *mut c_void,
    suppress_background: i32,
    suppress_external: i32,
}

#[link(name = "gdiplus")]
unsafe extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    fn GdiplusShutdown(token: usize);
    fn GdipLoadImageFromFile(filename: *const u16, image: *mut *mut c_void) -> i32;
    fn GdipGetImageWidth(image: *mut c_void, width: *mut u32) -> i32;
    fn GdipGetImageHeight(image: *mut c_void, height: *mut u32) -> i32;
    fn GdipCreateFromHDC(hdc: *mut c_void, graphics: *mut *mut c_void) -> i32;
    fn GdipDrawImageRectI(
        graphics: *mut c_void,
        image: *mut c_void,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipDisposeImage(image: *mut c_void) -> i32;
}

/// Jeton GDI+. À éteindre quand les fenêtres sont détruites.
pub(crate) struct Session {
    token: usize,
}

/// Image tenue par GDI+, jamais exposée comme tampon.
pub(crate) struct LoadedImage {
    ptr: *mut c_void,
}

impl Drop for LoadedImage {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { GdipDisposeImage(self.ptr) };
        }
    }
}

impl Session {
    pub(crate) fn start() -> Option<Self> {
        let input = GdiplusStartupInput {
            version: 1,
            callback: std::ptr::null_mut(),
            suppress_background: 0,
            suppress_external: 0,
        };
        let mut token = 0usize;
        let status = unsafe { GdiplusStartup(&mut token, &input, std::ptr::null_mut()) };
        if status != 0 {
            return None;
        }
        Some(Self { token })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe { GdiplusShutdown(self.token) };
    }
}

impl LoadedImage {
    pub(crate) fn load(path: &Path) -> Option<Self> {
        let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        wide.push(0);
        let mut ptr = std::ptr::null_mut();
        let status = unsafe { GdipLoadImageFromFile(wide.as_ptr(), &mut ptr) };
        if status != 0 || ptr.is_null() {
            return None;
        }
        Some(Self { ptr })
    }

    fn size(&self) -> Option<(u32, u32)> {
        let mut w = 0u32;
        let mut h = 0u32;
        unsafe {
            if GdipGetImageWidth(self.ptr, &mut w) != 0 || GdipGetImageHeight(self.ptr, &mut h) != 0
            {
                return None;
            }
        }
        Some((w, h))
    }
}

/// Dessine l'image entière, centrée, sans la recadrer. Le fond reste noir.
pub(crate) fn draw_fitted(hdc: HDC, image: &LoadedImage, dst_w: i32, dst_h: i32) {
    let Some((src_w, src_h)) = image.size() else {
        return;
    };
    let (x, y, w, h) = fitted_rect(dst_w, dst_h, src_w, src_h);
    unsafe {
        let mut graphics = std::ptr::null_mut();
        if GdipCreateFromHDC(hdc.0, &mut graphics) != 0 || graphics.is_null() {
            return;
        }
        let _ = GdipDrawImageRectI(graphics, image.ptr, x, y, w, h);
        let _ = GdipDeleteGraphics(graphics);
    }
}

/// Rectangle de destination qui contient l'image entière.
pub(crate) fn fitted_rect(dst_w: i32, dst_h: i32, src_w: u32, src_h: u32) -> (i32, i32, i32, i32) {
    if dst_w <= 0 || dst_h <= 0 || src_w == 0 || src_h == 0 {
        return (0, 0, dst_w.max(0), dst_h.max(0));
    }
    let dst_w = i64::from(dst_w);
    let dst_h = i64::from(dst_h);
    let src_w = i64::from(src_w);
    let src_h = i64::from(src_h);
    let (w, h) = if dst_w * src_h <= dst_h * src_w {
        (dst_w, dst_w * src_h / src_w)
    } else {
        (dst_h * src_w / src_h, dst_h)
    };
    let x = (dst_w - w) / 2;
    let y = (dst_h - h) / 2;
    (x as i32, y as i32, w as i32, h as i32)
}

#[cfg(test)]
mod tests {
    use super::fitted_rect;

    #[test]
    fn fit_keeps_the_whole_image() {
        let (x, y, w, h) = fitted_rect(1920, 1080, 1000, 1000);
        assert_eq!((x, y, w, h), (420, 0, 1080, 1080));
        let (x, y, w, h) = fitted_rect(1920, 1080, 1920, 1080);
        assert_eq!((x, y, w, h), (0, 0, 1920, 1080));
    }
}
