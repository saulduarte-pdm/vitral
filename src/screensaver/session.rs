//! Enchaîne la lecture, le plan et les fenêtres.
//!
//! Case décochée, lot vide, `/c`, ou STOP d'une instance ouverte : retour
//! immédiat, aucune fenêtre. Le bureau et `state.json` ne sont pas écrits.
//! Le plein écran gèle la session avant le cache et la reprend à la sortie.

use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::WindowsAndMessaging::SetProcessDPIAware;

use super::args::Mode;
use super::coverage::{first_image, plan_from_amorce, Content};
use super::host;
use super::paint::{self, LoadedImage};
use super::read_state;
use super::registry;
use super::signal;
use super::windows::{take_fullscreen, take_preview, Cover};
use crate::rotation;
use crate::wallpaper;

pub(crate) fn run(mode: Mode) {
    if matches!(mode, Mode::Configure) {
        return;
    }
    if !registry::is_enabled() {
        return;
    }
    // Plein écran seulement : l'aperçu du panneau ne gèle pas la session.
    // STOP répond avant toute fenêtre. Vitral fermé : pas de pipe, phase 1.
    let _resume = if matches!(mode, Mode::FullScreen) {
        let contacted = host::contact();
        if signal::gate_for(host::answer_of(&contacted)) == signal::Gate::Exit {
            return;
        }
        match contacted {
            Some(Ok(guard)) => Some(guard),
            _ => None,
        }
    } else {
        None
    };
    unsafe {
        let _ = SetProcessDPIAware();
    }
    let persisted = read_state::load_readonly();
    let rows = assemble(&persisted);
    let Some(rows) = rows else {
        return;
    };
    match mode {
        Mode::Configure => {}
        Mode::FullScreen => show_fullscreen(rows),
        Mode::Preview(parent) => show_preview(parent, &rows),
    }
}

fn assemble(persisted: &read_state::Persisted) -> Option<Vec<(RECT, Content)>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let rows = (|| {
        let dw = wallpaper::open_desktop_wallpaper().ok()?;
        let n = wallpaper::monitor_count(&dw).ok()? as usize;
        let cover: Vec<usize> = (0..n)
            .filter(|i| wallpaper::monitor_connected(&dw, *i as u32))
            .collect();
        let disabled = &persisted.disabled_screens;
        let usable = rotation::indices_ecrans_actifs(n, |i| {
            wallpaper::monitor_connected(&dw, i as u32) && !disabled.contains(&i)
        });
        let plan = plan_from_amorce(true, &cover, &usable, &persisted.amorce, &|p| p.exists())?;
        let mut rows = Vec::with_capacity(plan.len());
        for (index, content) in plan {
            if let Ok(rect) = wallpaper::monitor_rect(&dw, index as u32) {
                rows.push((rect, content));
            }
        }
        if rows.is_empty() {
            None
        } else {
            Some(rows)
        }
    })();
    unsafe {
        CoUninitialize();
    }
    rows
}

fn show_fullscreen(rows: Vec<(RECT, Content)>) {
    let Some(_paint) = paint::Session::start() else {
        return;
    };
    let mut covers = Vec::with_capacity(rows.len());
    let mut any_image = false;
    for (rect, content) in rows {
        let image = match content {
            Content::Image(path) => LoadedImage::load(&path),
            Content::Black => None,
        };
        any_image |= image.is_some();
        covers.push(Cover { rect, image });
    }
    if !any_image {
        return;
    }
    take_fullscreen(covers);
}

fn show_preview(parent: isize, rows: &[(RECT, Content)]) {
    let plan: Vec<(usize, Content)> = rows
        .iter()
        .map(|(_, content)| (0usize, content.clone()))
        .collect();
    let Some(path) = first_image(&plan) else {
        return;
    };
    let Some(_paint) = paint::Session::start() else {
        return;
    };
    let Some(image) = LoadedImage::load(path) else {
        return;
    };
    take_preview(parent, image);
}
