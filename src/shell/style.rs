use egui::{Color32, CornerRadius, Stroke};

use crate::config;

pub fn set_style(ctx: &egui::Context) {
	let config = config::get();
	ctx.options_mut(|o| o.zoom_with_keyboard = false);
	ctx.all_styles_mut(|style| {
		let outline = Stroke::new(1.0, Color32::WHITE);

		style.interaction.selectable_labels = false;

		style.visuals.widgets.inactive.fg_stroke.color = Color32::from_hex(config.ui.colors.primary).unwrap();
		style.visuals.widgets.active.fg_stroke.color = Color32::from_hex(config.ui.colors.primary).unwrap();
		style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_hex(config.ui.colors.primary).unwrap();
		style.visuals.weak_text_color = Color32::from_hex(config.ui.colors.secondary).ok();

		style.visuals.panel_fill = Color32::from_hex(config.ui.colors.background).unwrap();
		style.visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
		style.visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
		style.visuals.widgets.active.corner_radius = CornerRadius::ZERO;
		style.visuals.widgets.open.corner_radius = CornerRadius::ZERO;

		style.visuals.widgets.inactive.bg_stroke = outline;
		style.visuals.widgets.hovered.bg_stroke = outline;
		style.visuals.widgets.active.bg_stroke = outline;
		style.visuals.widgets.active.fg_stroke = outline;
	});
}