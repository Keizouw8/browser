use std::collections::HashMap;

use egui_winit::winit::{self, event_loop::EventLoopProxy};
use winit::window::{Window};

mod tab;

use tab::Tab;

use crate::ipc::Event;

pub struct Browser {
	tabs: HashMap<usize, Tab>,
	tabs_order: Vec<usize>,
	active_tab: usize,
	proxy: EventLoopProxy<Event>
}

impl Browser {
	pub fn new(proxy: EventLoopProxy<Event>) -> Self {
		Self {
			tabs: HashMap::new(),
			tabs_order: Vec::new(),
			active_tab: 0,
			proxy
		}
	}

	pub fn active_tab_mut(&mut self) -> &mut Tab {
		self.tabs.get_mut(&self.active_tab).unwrap()
	}

	pub fn focus(&mut self, id: usize) {
		if let Some(tab) = self.tabs.get_mut(&self.active_tab) {
			tab.unfocus();
		}
		if let Some(tab) = self.tabs.get_mut(&id) {
			tab.focus();
			self.active_tab = id;
		}
	}

	pub fn close_tab(&mut self) {
		self.close_tab_id(self.active_tab);
	}

	pub fn close_tab_id(&mut self, id: usize) {
		let Some(idx) = self.tabs_order.iter().position(|&t| t == id) else { return };
		self.tabs_order.remove(idx);
		self.tabs.remove(&id);
		
		if self.tabs.is_empty() {
			return;
		}

		if id == self.active_tab {
			self.focus(self.tabs_order[idx.min(self.tabs_order.len() - 1)]);
		}
	}

	pub fn is_empty(&self) -> bool {
		self.tabs.is_empty()
	}

	pub fn new_tab(&mut self, window: &Window) {
		let tab = Tab::new(window, self.proxy.clone());
		let id = tab.id;
		self.tabs_order.push(id);
		self.tabs.insert(id, tab);
		self.focus(id);
		let _ = self.proxy.send_event(Event::FocusAddress);
	}

	pub fn resize(&mut self, window: &Window) {
		for value in self.tabs.values_mut() {
			value.resize(window);
		}
	}

	pub fn tabs(&self) -> impl Iterator<Item = &Tab> {
		self.tabs_order.iter().filter_map(|id| self.tabs.get(id))
	}
}