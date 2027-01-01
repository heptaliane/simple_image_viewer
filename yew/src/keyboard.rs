use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gloo::events::EventListener;
use gloo::utils::document;
use shared::config::ViewerConfig;
use shared::event;
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent as DomKeyboardEvent;

use crate::tauri::emit_without_args;

fn next_image() {
    emit_without_args(event::TauriEvent::NextFile.as_ref());
}

fn prev_image() {
    emit_without_args(event::TauriEvent::PrevFile.as_ref());
}

fn next_directory() {
    emit_without_args(event::TauriEvent::NextDirectory.as_ref());
}

fn prev_directory() {
    emit_without_args(event::TauriEvent::PrevDirectory.as_ref())
}

fn handle_keyboard_event(
    keymap: &HashMap<String, event::KeyboardEvent>,
    event: &DomKeyboardEvent,
) {
    match keymap.get(&event.code()) {
        Some(event::KeyboardEvent::NextImage) => next_image(),
        Some(event::KeyboardEvent::PrevImage) => prev_image(),
        Some(event::KeyboardEvent::NextDirectory) => next_directory(),
        Some(event::KeyboardEvent::PrevDirectory) => prev_directory(),
        _ => (),
    }
}

pub struct KeyboardEventHandler {
    keymap: Rc<RefCell<HashMap<String, event::KeyboardEvent>>>,
}

impl KeyboardEventHandler {
    pub fn new() -> Self {
        Self {
            keymap: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    pub fn load_config(&self, config: &ViewerConfig) {
        let new_keymap = config
            .keymap
            .iter()
            .flat_map(|(event, keys)| {
                keys.iter()
                    .map(move |key| (key.clone(), (*event).clone()))
            })
            .collect();
        *self.keymap.borrow_mut() = new_keymap;
    }

    pub fn listen(&self) -> EventListener {
        let keymap = self.keymap.clone();
        EventListener::new(&document(), "keydown", move |event| {
            if let Some(event) = event.dyn_ref::<DomKeyboardEvent>() {
                let keymap = keymap.borrow();
                handle_keyboard_event(&keymap, event);
            }
        })
    }
}
