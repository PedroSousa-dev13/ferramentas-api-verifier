use crate::core::provider::ProbeStatus;

pub(crate) fn apply(ctx: &egui::Context, dark_mode: bool) {
    if dark_mode {
        ctx.set_visuals(egui::Visuals::dark());
    } else {
        ctx.set_visuals(egui::Visuals::light());
    }
}

pub(crate) fn status_color(status: ProbeStatus) -> egui::Color32 {
    match status {
        ProbeStatus::Ok => egui::Color32::from_rgb(40, 180, 90),
        ProbeStatus::Deprecated => egui::Color32::from_rgb(200, 60, 60),
        ProbeStatus::NoPermission => egui::Color32::from_rgb(220, 140, 40),
        ProbeStatus::RateLimited => egui::Color32::from_rgb(200, 180, 40),
        ProbeStatus::ProviderError => egui::Color32::from_rgb(180, 80, 180),
        ProbeStatus::Inconclusive => egui::Color32::from_rgb(120, 120, 120),
        ProbeStatus::Pending => egui::Color32::from_rgb(100, 100, 100),
    }
}
