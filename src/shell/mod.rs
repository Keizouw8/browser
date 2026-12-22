use std::sync::Arc;
use egui_winit::winit;
use winit::event::WindowEvent;
use winit::dpi::PhysicalSize;
use winit::window::{Window};

mod gpu;
mod style;
mod ui;

use crate::browser::Browser;
#[cfg(target_os = "macos")]
use crate::compatibility::mac_menu::EditAction;
use gpu::Gpu;
use ui::UI;

pub struct Shell {
	gpu: Gpu,
	ctx: egui::Context,
	state: egui_winit::State,
	ui: UI,
	pending_events: Vec<egui::Event>
}

impl Shell {
	pub fn new(window: Arc<Window>) -> Self {
		let ctx = egui::Context::default();
		let viewport_id = ctx.viewport_id();
		let state = egui_winit::State::new(
			ctx.clone(),
			viewport_id,
			&window,
			Some(window.scale_factor() as f32),
			None,
			None
		);

		let gpu = pollster::block_on(Gpu::new(window.clone()));

		style::set_style(&ctx);
		
		Self {
			gpu, ctx, state, ui: UI::new(), pending_events: Vec::new()
		}
	}

	pub fn handle_window_event (&mut self, window: &Window, event: &WindowEvent) {
		let response = self.state.on_window_event(window, event);
		if response.repaint { window.request_redraw(); }
	}

	pub fn focus_address (&mut self) {
		self.ui.should_focus = true;
	}

	#[cfg(target_os = "macos")]
	pub fn handle_edit_action(&mut self, window: &Window, action: EditAction) {
		let push_key = |events: &mut Vec<egui::Event>, key: egui::Key, modifiers: egui::Modifiers| {
			for pressed in [true, false] {
				events.push(egui::Event::Key {
					key,
					physical_key: Some(key),
					pressed,
					repeat: false,
					modifiers,
				});
			}
		};

		match action {
			EditAction::Copy => self.pending_events.push(egui::Event::Copy),
			EditAction::Cut => self.pending_events.push(egui::Event::Cut),
			EditAction::Paste => {
				if let Some(text) = self.state.clipboard_text() {
					let text = text.replace("\r\n", "\n");
					if !text.is_empty() {
						self.pending_events.push(egui::Event::Paste(text));
					}
				}
			}
			EditAction::SelectAll => push_key(&mut self.pending_events, egui::Key::A, egui::Modifiers::COMMAND),
			EditAction::Undo => push_key(&mut self.pending_events, egui::Key::Z, egui::Modifiers::COMMAND),
			EditAction::Redo => {
				push_key(
					&mut self.pending_events,
					egui::Key::Z,
					egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
				);
			}
		}

		window.request_redraw();
	}
	
	pub fn redraw(&mut self, window: &Window, browser: &mut Browser) {
		let mut raw_input = self.state.take_egui_input(window);
		raw_input.events.append(&mut self.pending_events);
		let ui_output = self.ctx.run_ui(raw_input, |ui| self.ui.draw(ui, browser));

		self.state.handle_platform_output(window, ui_output.platform_output);
		let primitives = self.ctx.tessellate(ui_output.shapes, ui_output.pixels_per_point);

		self.gpu.render(window, &primitives, ui_output.textures_delta, ui_output.pixels_per_point);
	}

	pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
		self.gpu.resize(new_size);
	}
}