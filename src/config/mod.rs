use std::sync::OnceLock;

static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Debug)]
pub struct Colors {
	pub background: &'static str,
	pub primary: &'static str,
	pub secondary: &'static str
}

#[derive(Debug)]
pub struct UI {
	pub sidebar_width: f32,
	pub colors: Colors
}

#[derive(Debug)]
pub struct Browser {
	pub default_url: String,
	pub search_engine: String
}

#[derive(Debug)]
pub struct Config {
	pub ui: UI,
	pub browser: Browser
}

impl Default for Config {
	fn default() -> Self {
		Self {
			ui: UI {
				sidebar_width: 200.0,
				colors: Colors {
					background: "#000000",
					primary: "#ffffff",
					secondary: ""
				}
			},
			browser: Browser {
				default_url: "about:blank".into(),
				search_engine: "https://www.google.com/search".into()
			}
		}
	}
}

pub fn load() {
	let config = Config::default();
	CONFIG.set(config).expect("error setting config");
}

pub fn get() -> &'static Config {
	CONFIG.get().expect("config undefined")
}