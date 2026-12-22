use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::NSApplication;

use crate::ipc::Event;

const FILE_NEW_TAB: &str = "file.new_tab";
const FILE_OPEN_LOCATION: &str = "file.open_location";
const FILE_CLOSE_TAB: &str = "file.close_tab";

const VIEW_RELOAD: &str = "view.reload";
const VIEW_ZOOM_IN: &str = "view.zoom_in";
const VIEW_ZOOM_OUT: &str = "view.zoom_out";
const VIEW_ZOOM_RESET: &str = "view.zoom_reset";

pub fn menu_to_event(id: &MenuId) -> Option<Event> {
	match id.as_ref() {
		FILE_NEW_TAB => Some(Event::NewTab),
		FILE_OPEN_LOCATION => Some(Event::FocusAddress),
		FILE_CLOSE_TAB => Some(Event::CloseTab),
		VIEW_RELOAD => Some(Event::Reload),
		VIEW_ZOOM_IN => Some(Event::ZoomIn),
		VIEW_ZOOM_OUT => Some(Event::ZoomOut),
		VIEW_ZOOM_RESET => Some(Event::ZoomReset),
		_ => None,
	}
}

const EDIT_UNDO: &str = "edit.undo";
const EDIT_REDO: &str = "edit.redo";
const EDIT_CUT: &str = "edit.cut";
const EDIT_COPY: &str = "edit.copy";
const EDIT_PASTE: &str = "edit.paste";
const EDIT_SELECT_ALL: &str = "edit.select_all";

#[derive(Debug, Clone, Copy)]
pub enum EditAction {
	Undo,
	Redo,
	Cut,
	Copy,
	Paste,
	SelectAll,
}

impl EditAction {
	pub fn from_menu_id(id: &MenuId) -> Option<Self> {
		match id.as_ref() {
			EDIT_UNDO => Some(Self::Undo),
			EDIT_REDO => Some(Self::Redo),
			EDIT_CUT => Some(Self::Cut),
			EDIT_COPY => Some(Self::Copy),
			EDIT_PASTE => Some(Self::Paste),
			EDIT_SELECT_ALL => Some(Self::SelectAll),
			_ => None,
		}
	}

	pub fn send_to_responder(self) {
		let Some(mtm) = MainThreadMarker::new() else { return };
		let app = NSApplication::sharedApplication(mtm);
		let selector = match self {
			Self::Undo => sel!(undo:),
			Self::Redo => sel!(redo:),
			Self::Cut => sel!(cut:),
			Self::Copy => sel!(copy:),
			Self::Paste => sel!(paste:),
			Self::SelectAll => sel!(selectAll:),
		};
		unsafe {
			app.sendAction_to_from(selector, None, None);
		}
	}
}

pub fn egui_has_focus() -> bool {
	let Some(mtm) = MainThreadMarker::new() else { return false };
	let app = NSApplication::sharedApplication(mtm);
	let Some(window) = app.keyWindow() else { return false };
	let (Some(responder), Some(content_view)) = (window.firstResponder(), window.contentView()) else {
		return false;
	};
	Retained::as_ptr(&responder).cast::<()>() == Retained::as_ptr(&content_view).cast::<()>()
}

pub fn create_macos_menu() -> Menu {
	let app_menu = Submenu::with_items("browser", true, &[
		&PredefinedMenuItem::hide(None),
		&PredefinedMenuItem::hide_others(None),
		&PredefinedMenuItem::show_all(None),
		&PredefinedMenuItem::separator(),
		&PredefinedMenuItem::quit(None),
	]).unwrap();

	let file_menu = Submenu::with_items("file", true, &[
		&MenuItem::with_id(FILE_NEW_TAB, "New Tab", true, Some(Accelerator::new(Modifiers::META, Code::KeyT))),
		&MenuItem::with_id(FILE_OPEN_LOCATION, "Open Location", true, Some(Accelerator::new(Modifiers::META, Code::KeyL))),
		&MenuItem::with_id(FILE_CLOSE_TAB, "Close Tab", true, Some(Accelerator::new(Modifiers::META, Code::KeyW)))
	]).unwrap();
	
	let edit_menu = Submenu::with_items("Edit", true, &[
		&MenuItem::with_id(EDIT_UNDO, "Undo", true, Some(Accelerator::new(Modifiers::META, Code::KeyZ))),
		&MenuItem::with_id(
			EDIT_REDO,
			"Redo",
			true,
			Some(Accelerator::new(Modifiers::META | Modifiers::SHIFT, Code::KeyZ)),
		),
		&PredefinedMenuItem::separator(),
		&MenuItem::with_id(EDIT_CUT, "Cut", true, Some(Accelerator::new(Modifiers::META, Code::KeyX))),
		&MenuItem::with_id(EDIT_COPY, "Copy", true, Some(Accelerator::new(Modifiers::META, Code::KeyC))),
		&MenuItem::with_id(EDIT_PASTE, "Paste", true, Some(Accelerator::new(Modifiers::META, Code::KeyV))),
		&MenuItem::with_id(EDIT_SELECT_ALL, "Select All", true, Some(Accelerator::new(Modifiers::META, Code::KeyA))),
	]).unwrap();

	let view_menu = Submenu::with_items("View", true, &[
		&MenuItem::with_id(VIEW_RELOAD, "Reload This Page", true, Some(Accelerator::new(Modifiers::META, Code::KeyR))),
		&MenuItem::with_id(VIEW_ZOOM_RESET, "Actual Size", true, Some(Accelerator::new(Modifiers::META, Code::Digit0))),
		&MenuItem::with_id(VIEW_ZOOM_IN, "Zoom In", true, Some(Accelerator::new(Modifiers::META, Code::Equal))),
		&MenuItem::with_id(VIEW_ZOOM_OUT, "Zoom Out", true, Some(Accelerator::new(Modifiers::META, Code::Minus)))
	]).unwrap();

	let menu = Menu::new();
	menu.append_items(&[&app_menu, &file_menu, &edit_menu, &view_menu]).unwrap();
	menu
}
