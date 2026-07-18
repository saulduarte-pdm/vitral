//! Diagnostic des APIs Windows d'etat des ecrans.
//!
//! Compare quatre sources d'information sur les moniteurs connectes/allumes :
//! IDesktopWallpaper (utilise par l'app pour la rotation), GDI classique
//! (EnumDisplayMonitors, GetSystemMetrics), EnumDisplayDevices (StateFlags),
//! et QueryDisplayConfig (topologie active du bureau).
//!
//! But : identifier quelle API refuse correctement un ecran ETEINT (mais
//! toujours branche), cas ou monitor_connected (src/wallpaper.rs) se trompe
//! aujourd'hui car GetMonitorRECT reste valide.
//!
//! Lancement : `cargo run --example diag_ecrans` (aucun argument).

use windows::core::{Result as WinResult, PCWSTR};
use windows::Win32::Devices::Display::{
    DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig,
    DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_DEVICE_INFO_HEADER,
    DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_TARGET_DEVICE_NAME,
    QDC_ONLY_ACTIVE_PATHS,
};
use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, DISPLAY_DEVICEW,
    DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICE_MIRRORING_DRIVER,
    HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, MONITORINFOF_PRIMARY, SM_CMONITORS,
};

fn main() {
    // COM en STA : requis par IDesktopWallpaper (meme init que src/main.rs).
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    println!("=== IDesktopWallpaper ===");
    diag_idesktop_wallpaper();

    println!();
    println!("=== GDI (EnumDisplayMonitors + GetSystemMetrics) ===");
    diag_gdi();

    println!();
    println!("=== EnumDisplayDevices ===");
    diag_enum_display_devices();

    println!();
    println!("=== QueryDisplayConfig (QDC_ONLY_ACTIVE_PATHS) ===");
    diag_query_display_config();

    unsafe {
        CoUninitialize();
    }
}

/// Convertit un buffer UTF-16 fixe (tableau C, termine par \0) en String.
fn wstr_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

// --- 1. IDesktopWallpaper ---------------------------------------------

fn diag_idesktop_wallpaper() {
    let dw: WinResult<IDesktopWallpaper> =
        unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) };
    let dw = match dw {
        Ok(dw) => dw,
        Err(e) => {
            println!("  CoCreateInstance(IDesktopWallpaper) a echoue: {e:?}");
            return;
        }
    };

    let count = match unsafe { dw.GetMonitorDevicePathCount() } {
        Ok(c) => c,
        Err(e) => {
            println!("  GetMonitorDevicePathCount a echoue: {e:?}");
            return;
        }
    };
    println!("  GetMonitorDevicePathCount = {count}");

    for i in 0..count {
        let id = match unsafe { dw.GetMonitorDevicePathAt(i) } {
            Ok(id) => id,
            Err(e) => {
                println!("  [{i}] GetMonitorDevicePathAt a echoue: {e:?}");
                continue;
            }
        };
        let device_path = unsafe { id.to_hstring() }
            .map(|h| h.to_string_lossy())
            .unwrap_or_else(|e| format!("<erreur conversion: {e:?}>"));

        let rect_txt = match unsafe { dw.GetMonitorRECT(PCWSTR(id.as_ptr())) } {
            Ok(rect) => format!(
                "Ok(l={},t={},r={},b={})",
                rect.left, rect.top, rect.right, rect.bottom
            ),
            Err(e) => format!("Err({e:?})"),
        };

        let wallpaper_txt = match unsafe { dw.GetWallpaper(PCWSTR(id.as_ptr())) } {
            Ok(w) => unsafe { w.to_hstring() }
                .map(|h| h.to_string_lossy())
                .unwrap_or_else(|e| format!("<erreur conversion: {e:?}>")),
            Err(e) => format!("Err({e:?})"),
        };

        println!(
            "  [{i}] device_path={device_path} GetMonitorRECT={rect_txt} GetWallpaper={wallpaper_txt}"
        );
    }
}

// --- 2. GDI -------------------------------------------------------------

unsafe extern "system" fn enum_monitor_callback(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let liste = &mut *(lparam.0 as *mut Vec<(HMONITOR, RECT, u32)>);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmonitor, &mut info as *mut MONITORINFOEXW as *mut _).as_bool() {
        liste.push((
            hmonitor,
            info.monitorInfo.rcMonitor,
            info.monitorInfo.dwFlags,
        ));
    }
    BOOL(1)
}

fn diag_gdi() {
    let n = unsafe { GetSystemMetrics(SM_CMONITORS) };
    println!("  GetSystemMetrics(SM_CMONITORS) = {n}");

    let mut moniteurs: Vec<(HMONITOR, RECT, u32)> = Vec::new();
    let lparam = LPARAM(&mut moniteurs as *mut _ as isize);
    let ok = unsafe { EnumDisplayMonitors(None, None, Some(enum_monitor_callback), lparam) };
    println!("  EnumDisplayMonitors a reussi = {}", ok.as_bool());
    println!("  {} moniteur(s) enumere(s) :", moniteurs.len());
    for (h, rect, flags) in &moniteurs {
        let primaire = flags & MONITORINFOF_PRIMARY != 0;
        println!(
            "    HMONITOR={:#x} rect=(l={},t={},r={},b={}) primaire={primaire}",
            h.0 as isize, rect.left, rect.top, rect.right, rect.bottom
        );
    }
}

// --- 3. EnumDisplayDevices -----------------------------------------------

fn decode_state_flags(flags: u32) -> String {
    let mut parts = Vec::new();
    if flags & DISPLAY_DEVICE_ACTIVE != 0 {
        parts.push("ACTIVE");
    }
    if flags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0 {
        parts.push("ATTACHED_TO_DESKTOP");
    }
    if flags & DISPLAY_DEVICE_MIRRORING_DRIVER != 0 {
        parts.push("MIRRORING_DRIVER");
    }
    if parts.is_empty() {
        "(aucun)".to_string()
    } else {
        parts.join("|")
    }
}

fn diag_enum_display_devices() {
    let mut adapter_idx = 0u32;
    loop {
        let mut adapter = DISPLAY_DEVICEW {
            cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        let ok = unsafe { EnumDisplayDevicesW(PCWSTR::null(), adapter_idx, &mut adapter, 0) };
        if !ok.as_bool() {
            break;
        }
        let adapter_name = wstr_to_string(&adapter.DeviceName);
        let adapter_string = wstr_to_string(&adapter.DeviceString);
        println!(
            "  Adaptateur[{adapter_idx}] DeviceName={adapter_name} DeviceString={adapter_string} StateFlags={:#010x} [{}]",
            adapter.StateFlags,
            decode_state_flags(adapter.StateFlags)
        );

        // Moniteurs rattaches a cet adaptateur : meme appel, en passant le nom
        // de l'adaptateur comme premier parametre.
        let adapter_name_wide: Vec<u16> = adapter_name.encode_utf16().chain(Some(0)).collect();
        let mut monitor_idx = 0u32;
        loop {
            let mut monitor = DISPLAY_DEVICEW {
                cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            let ok = unsafe {
                EnumDisplayDevicesW(
                    PCWSTR(adapter_name_wide.as_ptr()),
                    monitor_idx,
                    &mut monitor,
                    0,
                )
            };
            if !ok.as_bool() {
                break;
            }
            let m_name = wstr_to_string(&monitor.DeviceName);
            let m_string = wstr_to_string(&monitor.DeviceString);
            println!(
                "    Moniteur[{monitor_idx}] DeviceName={m_name} DeviceString={m_string} StateFlags={:#010x} [{}]",
                monitor.StateFlags,
                decode_state_flags(monitor.StateFlags)
            );
            monitor_idx += 1;
        }

        adapter_idx += 1;
    }
}

// --- 4. QueryDisplayConfig ------------------------------------------------

fn diag_query_display_config() {
    let mut num_paths = 0u32;
    let mut num_modes = 0u32;
    let res = unsafe {
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut num_paths, &mut num_modes)
    };
    if res.is_err() {
        println!("  GetDisplayConfigBufferSizes a echoue: {res:?}");
        return;
    }
    println!("  GetDisplayConfigBufferSizes: {num_paths} path(s), {num_modes} mode(s)");

    let mut paths: Vec<DISPLAYCONFIG_PATH_INFO> = vec![Default::default(); num_paths as usize];
    let mut modes: Vec<DISPLAYCONFIG_MODE_INFO> = vec![Default::default(); num_modes as usize];
    let res = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut num_paths,
            paths.as_mut_ptr(),
            &mut num_modes,
            modes.as_mut_ptr(),
            None,
        )
    };
    if res.is_err() {
        println!("  QueryDisplayConfig a echoue: {res:?}");
        return;
    }

    println!("  {num_paths} path(s) actif(s) :");
    for (i, path) in paths.iter().take(num_paths as usize).enumerate() {
        println!(
            "    Path[{i}] sourceId={} targetId={} targetAvailable={}",
            path.sourceInfo.id,
            path.targetInfo.id,
            path.targetInfo.targetAvailable.as_bool()
        );

        let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                size: std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
                adapterId: path.targetInfo.adapterId,
                id: path.targetInfo.id,
            },
            ..Default::default()
        };
        let ret = unsafe { DisplayConfigGetDeviceInfo(&mut name.header) };
        if ret == 0 {
            let friendly = wstr_to_string(&name.monitorFriendlyDeviceName);
            println!("      nom convivial={friendly}");
        } else {
            println!("      DisplayConfigGetDeviceInfo a echoue: code={ret}");
        }
    }
}
