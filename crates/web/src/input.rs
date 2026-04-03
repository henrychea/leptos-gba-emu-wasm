use ironboy_core::KeyCode;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::KeyboardEvent;

pub type GameboyRef = Rc<RefCell<Option<ironboy_core::Gameboy>>>;

fn map_key_to_keycode(key: &str) -> Option<KeyCode> {
    match key {
        "ArrowUp" => Some(KeyCode::ArrowUp),
        "ArrowDown" => Some(KeyCode::ArrowDown),
        "ArrowLeft" => Some(KeyCode::ArrowLeft),
        "ArrowRight" => Some(KeyCode::ArrowRight),
        "z" | "Z" => Some(KeyCode::KeyZ),
        "c" | "C" => Some(KeyCode::KeyC),
        "Enter" => Some(KeyCode::Enter),
        "Backspace" => Some(KeyCode::Backspace),
        _ => None,
    }
}

fn should_prevent_default(key: &str) -> bool {
    matches!(
        key,
        "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Backspace"
    )
}

pub fn setup_input(gameboy: GameboyRef) {
    if let Ok(window) = web_sys::window().ok_or("window not available") {
        let gameboy_keydown = gameboy.clone();
        let keydown_closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
            if let Ok(keyboard_event) = event.dyn_into::<KeyboardEvent>() {
                let key = keyboard_event.key();
                let should_prevent = should_prevent_default(&key);

                if let Some(key_code) = map_key_to_keycode(&key) {
                    if let Ok(mut gb_opt) = gameboy_keydown.try_borrow_mut() {
                        if let Some(gameboy) = gb_opt.as_mut() {
                            match key_code {
                                KeyCode::ArrowUp
                                | KeyCode::ArrowDown
                                | KeyCode::ArrowLeft
                                | KeyCode::ArrowRight => {
                                    if !gameboy.mmu.joypad.held_direction.contains(&key_code) {
                                        gameboy.mmu.joypad.held_direction.push(key_code);
                                    }
                                }
                                _ => {
                                    if !gameboy.mmu.joypad.held_action.contains(&key_code) {
                                        gameboy.mmu.joypad.held_action.push(key_code);
                                    }
                                }
                            }
                        }
                    }
                }

                if should_prevent {
                    keyboard_event.prevent_default();
                }
            }
        }) as Box<dyn FnMut(_)>);

        let _ = window
            .add_event_listener_with_callback("keydown", keydown_closure.as_ref().unchecked_ref());
        keydown_closure.forget();

        let gameboy_keyup = gameboy.clone();
        let keyup_closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
            if let Ok(keyboard_event) = event.dyn_into::<KeyboardEvent>() {
                let key = keyboard_event.key();

                if let Some(key_code) = map_key_to_keycode(&key) {
                    if let Ok(mut gb_opt) = gameboy_keyup.try_borrow_mut() {
                        if let Some(gameboy) = gb_opt.as_mut() {
                            match key_code {
                                KeyCode::ArrowUp
                                | KeyCode::ArrowDown
                                | KeyCode::ArrowLeft
                                | KeyCode::ArrowRight => {
                                    gameboy.mmu.joypad.held_direction.retain(|&k| k != key_code);
                                }
                                _ => {
                                    gameboy.mmu.joypad.held_action.retain(|&k| k != key_code);
                                }
                            }
                        }
                    }
                }
            }
        }) as Box<dyn FnMut(_)>);

        let _ = window
            .add_event_listener_with_callback("keyup", keyup_closure.as_ref().unchecked_ref());
        keyup_closure.forget();
    }
}
