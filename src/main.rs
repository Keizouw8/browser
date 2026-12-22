#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use egui_winit::winit;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

mod config;
mod constants;
mod browser;
mod ipc;
mod compatibility;
mod shell;
use browser::Browser;
use shell::Shell;

#[cfg(target_os = "macos")]
use compatibility::mac_menu;
use ipc::Event;

struct App {
	shell: Option<Shell>,
	browser: Option<Browser>,
	window: Option<Arc<Window>>,
	proxy: EventLoopProxy<Event>,
	#[cfg(target_os = "macos")]
	menu: Option<muda::Menu>
}

impl App {
	pub fn new(proxy: EventLoopProxy<Event>) -> Self {
		Self {
			shell: None,
			browser: None,
			window: None,
			proxy,
			#[cfg(target_os = "macos")]
			menu: None
		}
	}
	
	fn redraw(&mut self) {
		if let (Some(window), Some(shell), Some(browser)) = (self.window.as_deref(), self.shell.as_mut(), self.browser.as_mut()) {
			shell.redraw(window, browser);
		}
	}
}

impl ApplicationHandler<Event> for App {
	fn resumed(&mut self, event_loop: &ActiveEventLoop) {
		if self.window.is_some() { return; }
		
		#[cfg(target_os = "macos")]
		if self.menu.is_none() {
			let menu = mac_menu::create_macos_menu();
			menu.init_for_nsapp();
			self.menu = Some(menu);
		}

		let attrs = Window::default_attributes().with_title("browser");
		let window = Arc::new(event_loop.create_window(attrs).unwrap());

		let shell = Shell::new(window.clone());
		let mut browser = Browser::new(self.proxy.clone());

		browser.new_tab(&window);
		
		self.window = Some(window);
		self.shell = Some(shell);
		self.browser = Some(browser);
	}
	
	fn user_event(&mut self, event_loop: &ActiveEventLoop, event: Event) {
		match event {
			#[cfg(target_os = "macos")]
			Event::EditMenu(action) => {
				if mac_menu::egui_has_focus() {
					if let (Some(window), Some(shell)) = (self.window.as_deref(), self.shell.as_mut()) {
						shell.handle_edit_action(window, action);
					}
				} else {
					action.send_to_responder();
				}
			}
			Event::NewTab => {
				if let (Some(window), Some(browser)) = (self.window.as_deref(), self.browser.as_mut()) {
					browser.new_tab(window);
					window.request_redraw();
				}
			}
			Event::CloseTab => {
				if let (Some(window), Some(browser)) = (self.window.as_deref(), self.browser.as_mut()) {
					browser.close_tab();
					if browser.is_empty() {
						event_loop.exit()
					} else {
						window.request_redraw();
					}
				}
			}
			Event::RedrawUI => {
				if let Some(window) = self.window.as_deref() {
					window.request_redraw();
				}
			}
			Event::FocusAddress => {
				if let (Some(window), Some(shell)) = (self.window.as_deref(), self.shell.as_mut()) {
					shell.focus_address();
					window.request_redraw();
				}
			}
			Event::ZoomIn => {
				if let Some(browser) = self.browser.as_mut() {
					browser.active_tab_mut().zoom_in();
				}
			}
			Event::ZoomOut => {
				if let Some(browser) = self.browser.as_mut() {
					browser.active_tab_mut().zoom_out();
				}
			}
			Event::ZoomReset => {
				if let Some(browser) = self.browser.as_mut() {
					browser.active_tab_mut().zoom_reset();
				}
			}
			Event::Reload => {
				if let Some(browser) = self.browser.as_mut() {
					browser.active_tab_mut().reload();
				}
			}
		}
	}

	fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
		if let (Some(window), Some(shell)) = (self.window.as_deref(), self.shell.as_mut()) {
			shell.handle_window_event(window, &event);
		}
		
		match event {
			WindowEvent::CloseRequested => event_loop.exit(),
			WindowEvent::Resized(new_size) => {
				if let (Some(window), Some(shell), Some(browser)) = (self.window.as_deref(), self.shell.as_mut(), self.browser.as_mut()) {
					shell.resize(new_size);
					browser.resize(window);
					window.request_redraw();
				}
			}
			WindowEvent::ScaleFactorChanged { .. } => {
				if let (Some(window), Some(browser)) = (self.window.as_deref(), self.browser.as_mut()) {
					browser.resize(window);
					window.request_redraw();
				}
			}
			WindowEvent::RedrawRequested => self.redraw(),
			_ => {}
		}
	}
}

fn main() {
	config::load();
	
	let mut builder = EventLoop::<Event>::with_user_event();
	#[cfg(target_os = "macos")]
	{
		use winit::platform::macos::EventLoopBuilderExtMacOS;
		builder.with_default_menu(false);
	}
	
	let event_loop = builder.build().unwrap();
	event_loop.set_control_flow(ControlFlow::Wait);
	
	let proxy = event_loop.create_proxy();
	let mut app = App::new(proxy.clone());

	#[cfg(target_os = "macos")]
	muda::MenuEvent::set_event_handler(Some(Arc::new(move |e| {
		if let Some(action) = mac_menu::EditAction::from_menu_id(&e.id) {
			let _ = proxy.send_event(Event::EditMenu(action));
		} else if let Some(event) = mac_menu::menu_to_event(&e.id) {
			let _ = proxy.send_event(event);
		}
	})));
	
	event_loop.run_app(&mut app).unwrap();
}
