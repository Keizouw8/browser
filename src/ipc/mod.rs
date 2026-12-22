#[cfg(target_os = "macos")]
use crate::compatibility::mac_menu::EditAction;

#[derive(Debug)]
pub enum Event {
	#[cfg(target_os = "macos")]
	EditMenu(EditAction),
	RedrawUI,
	NewTab,
	CloseTab,
	FocusAddress,
	Reload,
	ZoomIn,
	ZoomOut,
	ZoomReset
}