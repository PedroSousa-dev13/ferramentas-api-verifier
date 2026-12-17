//! Métricas de janela (tamanho inicial limitado à área útil do ecrã, posição centrada).

use eframe::egui;

/// Altura aproximada da moldura nativa (barra de título + bordas) no Windows.
/// O SO posiciona a janela *inteira*, pelo que centrar visualmente a área de
/// conteúdo exige descontar esta altura.
const FRAME_HEIGHT: f32 = 32.0;

pub(crate) struct WindowMetrics {
    pub size: egui::Vec2,
    pub min: egui::Vec2,
    pub pos: Option<egui::Pos2>,
}

#[cfg(windows)]
fn work_area_logical() -> Option<(f32, f32, f32, f32)> {
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    extern "system" {
        fn SetProcessDPIAware() -> i32;
        fn SystemParametersInfoW(
            action: u32,
            param: u32,
            pv: *mut core::ffi::c_void,
            winini: u32,
        ) -> i32;
        fn GetDpiForSystem() -> u32;
    }
    unsafe {
        SetProcessDPIAware();
        let mut rc = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let ok = SystemParametersInfoW(
            0x0030, // SPI_GETWORKAREA
            0,
            &mut rc as *mut Rect as *mut core::ffi::c_void,
            0,
        );
        if ok == 0 {
            return None;
        }
        let dpi = GetDpiForSystem();
        let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
        Some((
            rc.left as f32 / scale,
            rc.top as f32 / scale,
            (rc.right - rc.left) as f32 / scale,
            (rc.bottom - rc.top) as f32 / scale,
        ))
    }
}

#[cfg(not(windows))]
fn work_area_logical() -> Option<(f32, f32, f32, f32)> {
    None
}

/// Tamanho inicial (1280×820, limitado à área útil do ecrã), tamanho mínimo e posição centrada.
pub(crate) fn window_metrics(splash: bool) -> WindowMetrics {
    let mut w = 1280.0_f32;
    let mut h = 820.0_f32;
    let mut pos = None;
    if let Some((wx, wy, ww, wh)) = work_area_logical() {
        w = w.min(ww * 0.96);
        h = h.min(wh * 0.94);
        // a janela principal tem decorações: centra-se a moldura completa (w × h+moldura);
        // o splash não tem decorações, centra-se pelo seu próprio tamanho
        let (sw, sh) = if splash {
            (440.0, 260.0)
        } else {
            (w, h + FRAME_HEIGHT)
        };
        pos = Some(egui::pos2(wx + (ww - sw) / 2.0, wy + (wh - sh) / 2.0));
    }
    let min = egui::vec2(1024.0_f32.min(w), 700.0_f32.min(h));
    let size = if splash {
        egui::vec2(440.0, 260.0)
    } else {
        egui::vec2(w, h)
    };
    WindowMetrics { size, min, pos }
}
