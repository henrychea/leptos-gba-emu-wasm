use crate::gba_wrapper::{ButtonEvent, GbaEmulator};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

thread_local! {
    static LISTENERS_REGISTERED: RefCell<bool> = RefCell::new(false);
}

fn map_key(key: &str) -> Option<ButtonEvent> {
    match key {
        "ArrowUp" => Some(ButtonEvent::Up),
        "ArrowDown" => Some(ButtonEvent::Down),
        "ArrowLeft" => Some(ButtonEvent::Left),
        "ArrowRight" => Some(ButtonEvent::Right),
        "z" => Some(ButtonEvent::A),
        "x" => Some(ButtonEvent::B),
        "a" => Some(ButtonEvent::L),
        "s" => Some(ButtonEvent::R),
        "Enter" => Some(ButtonEvent::Start),
        "Backspace" => Some(ButtonEvent::Select),
        _ => None,
    }
}

pub fn setup_keyboard_listeners(emulator: Rc<RefCell<GbaEmulator>>) {
    LISTENERS_REGISTERED.with(|registered| {
        if *registered.borrow() {
            return;
        }
        *registered.borrow_mut() = true;

        let window = web_sys::window().unwrap();

        let emu = emulator.clone();
        let keydown = Closure::wrap(Box::new(move |event: KeyboardEvent| {
            if let Some(btn) = map_key(&event.key()) {
                event.prevent_default();
                emu.borrow_mut().update_input(btn, true);
            }
        }) as Box<dyn FnMut(KeyboardEvent)>);
        window
            .add_event_listener_with_callback("keydown", keydown.as_ref().unchecked_ref())
            .unwrap();
        keydown.forget();

        let emu = emulator.clone();
        let keyup = Closure::wrap(Box::new(move |event: KeyboardEvent| {
            if let Some(btn) = map_key(&event.key()) {
                event.prevent_default();
                emu.borrow_mut().update_input(btn, false);
            }
        }) as Box<dyn FnMut(KeyboardEvent)>);
        window
            .add_event_listener_with_callback("keyup", keyup.as_ref().unchecked_ref())
            .unwrap();
        keyup.forget();
    });
}
