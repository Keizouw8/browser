use std::sync::{ Arc, Mutex, atomic::{ AtomicUsize, Ordering } };

use egui_winit::winit::{ event_loop::EventLoopProxy, window::{Window} };
use url::{Host, Url};
use wry::{ Rect, WebView, WebViewBuilder, dpi::{LogicalPosition, LogicalSize} };

use crate::{config, ipc::Event};

static ID_GENERATOR: AtomicUsize = AtomicUsize::new(0);

pub struct TabState {
	pub title: String,
	pub url: String,
	pub address_bar: String,
	pub editing_address: bool,
	pub newtab: bool
}

impl TabState {
	pub fn set_url(&mut self, url: String) {
		self.url = url.clone();
		if !self.editing_address && !self.newtab { self.address_bar = url.clone() }
	}
	pub fn set_title(&mut self, title: String) {
		if !self.newtab {
			self.title = if title.len() == 0 { self.url.clone() } else { title.clone() }
		}
	}
}

#[derive(Clone)]
struct TabHandle {
	state: Arc<Mutex<TabState>>,
	proxy: EventLoopProxy<Event>
}

impl TabHandle {
	fn update(&self, f: impl FnOnce(&mut TabState)) {
		if let Ok(mut s) = self.state.lock() {
			f(&mut s);
		}
		let _ = self.proxy.send_event(Event::RedrawUI);
	}
	fn bind<T>(&self, f: impl Fn(&mut TabState, T) + 'static) -> impl Fn(T) + 'static {
		let this = self.clone();
		move |v| this.update(|s| f(s, v))
	}
}

pub struct Tab {
	pub id: usize,
	pub active: bool,
	pub state: Arc<Mutex<TabState>>,
	zoom: f64,
	webview: WebView
}

impl Tab {
	pub fn new(window: &Window, proxy: EventLoopProxy<Event>) -> Self {
		let config = config::get();
		let id = ID_GENERATOR.fetch_add(1, Ordering::Relaxed);

		let state = Arc::new(Mutex::new(TabState {
			title: "new tab".into(),
			url: config.browser.default_url.clone(),
			address_bar: "".into(),
			editing_address: false,
			newtab: true
		}));

		let handle = TabHandle { state: Arc::clone(&state), proxy };
		let builder = WebViewBuilder::new()
			.with_url(config.browser.default_url.clone())
			.with_bounds(webview_bounds(window))
			.with_on_page_load_handler({
				let h = handle.clone();
				move |_event, url| h.update(|s| s.set_url(url))
			})
			.with_document_title_changed_handler(handle.bind(TabState::set_title));

		#[cfg(target_os = "macos")]
		let builder = builder.with_user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/27.0 Safari/605.1.15");
		
		let webview = builder.build_as_child(window).unwrap();
		
		Self {
			id, webview, state,
			zoom: 1.0,
			active: false
		}
	}

	pub fn goto(&mut self, query: String) {
		let Some(url) = resolve_query(query) else { return };
		if let Ok(mut s) = self.state.lock() {
			s.url = url.clone();
			s.newtab = false;
		}
		
		let _ = self.webview.load_url(&url);
	}

	pub fn focus(&mut self) {
		self.active = true;
		let _ = self.webview.set_visible(true);
	}

	pub fn unfocus(&mut self) {
		self.active = false;
		let _ = self.webview.set_visible(false);
	}

	pub fn resize(&mut self, window: &Window) {
		let _ = self.webview.set_bounds(webview_bounds(window));
	}

	pub fn zoom_in(&mut self) {
		self.set_zoom(self.zoom + 0.1);
	}

	pub fn zoom_out(&mut self) {
		self.set_zoom(self.zoom - 0.1);
	}

	pub fn zoom_reset(&mut self) {
		self.set_zoom(1.0);
	}

	pub fn reload(&mut self) {
		let _ = self.webview.reload();
	}

	pub fn set_zoom(&mut self, zoom: f64) {
		self.zoom = zoom.clamp(0.1, 10.0);
		let _ = self.webview.zoom(self.zoom);
	}
}

fn webview_bounds(window: &Window) -> Rect {
	let config = config::get();
	let logical_size = window.inner_size().to_logical::<f32>(window.scale_factor());
	let width = (logical_size.width - config.ui.sidebar_width).max(0.0);
	let height = logical_size.height.max(0.0);

	Rect {
		position: LogicalPosition::new(config.ui.sidebar_width, 0.0).into(),
		size: LogicalSize::new(width, height).into()
	}
}

fn resolve_query(input: String) -> Option<String> {
	let config = config::get();
	let input = input.trim();

	if input.is_empty() {
		return None;
	}

	if let Ok(url) = Url::parse(input) {
		if match url.scheme() {
			"http" | "https" => url.has_host(),
			"file" | "about" => true,
			_ => false
		} {
			return Some(url.to_string())
		}
	}

	let scheme = if input == "localhost"
		|| input.starts_with("localhost:")
		|| input.starts_with("localhost/")
		|| input.starts_with("127.0.0.1")
		{ "http" } else { "https" };
	
	if let Ok(url) = Url::parse(&format!("{scheme}://{input}")) {
		if match url.host() {
			Some(Host::Domain(domain)) => domain == "localhost" || (domain.contains('.') && !domain.ends_with('.')),
			Some(Host::Ipv4(_)) | Some(Host::Ipv6(_)) => true,
			None => false
		} {
			return Some(url.to_string());
		}
	}

	let mut url = Url::parse(&config.browser.search_engine).ok()?;
	url.query_pairs_mut().append_pair("q", input);
	Some(url.to_string())
}