use egui::{ Frame, Label, Panel, RichText, Sense, text::{CCursor, CCursorRange} };

use crate::{browser::Browser, config};

pub struct UI {
	pub should_focus: bool
}

impl UI {
	pub fn new() -> Self {
		Self {
			should_focus: false
		}
	}
	
	pub fn draw(&mut self, ui: &mut egui::Ui, browser: &mut Browser) {
		let config = config::get();
		let frame = Frame::new().inner_margin(10);
		
		Panel::left("shell")
			.frame(frame)
			.exact_size(config.ui.sidebar_width)
			.resizable(false)
			.show(ui, |ui| {
				let tab = browser.active_tab_mut();
				let mut navigate_to = None;

				{
					let mut state = tab.state.lock().unwrap();
					let mut address_bar = egui::TextEdit::singleline(&mut state.address_bar).desired_width(f32::INFINITY).show(ui);
					state.editing_address = address_bar.response.has_focus();

					if self.should_focus {
						address_bar.response.request_focus();
						address_bar.state.cursor.set_char_range(Some(CCursorRange::two(
							CCursor::new(0),
							CCursor::new(state.address_bar.len())
						)));
						address_bar.state.store(ui.ctx(), address_bar.response.id);
						self.should_focus = false;
					}
					
					if address_bar.response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
						navigate_to = Some(state.address_bar.clone());
					}
				}

				if let Some(location) = navigate_to {
					tab.goto(location);
				}
				
				let mut focus_id = None;
				for tab in browser.tabs() {
					let mut title = RichText::new(tab.state.lock().unwrap().title.clone());
					
					if !tab.active {
						title = title.weak();
					}

					let tab_lclick = ui.add(Label::new(title)
						.sense(Sense::click()))
						.on_hover_cursor(egui::CursorIcon::Default);

					if tab_lclick.clicked() {
						focus_id = Some(tab.id);
					}
				}

				if let Some(id) = focus_id {
					browser.focus(id);
				}
			});
	}
}