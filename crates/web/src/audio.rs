use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

pub fn setup_interaction_listener(on_interact: impl Fn() + 'static) {
    let on_interact = Rc::new(on_interact);
    let called = Rc::new(Cell::new(false));

    let on_interact_click = on_interact.clone();
    let called_click = called.clone();
    let click_handler = Closure::wrap(Box::new(move || {
        if !called_click.get() {
            called_click.set(true);
            on_interact_click();
        }
    }) as Box<dyn FnMut()>);

    let on_interact_key = on_interact.clone();
    let called_key = called.clone();
    let key_handler = Closure::wrap(Box::new(move || {
        if !called_key.get() {
            called_key.set(true);
            on_interact_key();
        }
    }) as Box<dyn FnMut()>);

    if let Some(window) = web_sys::window() {
        let _ = window
            .add_event_listener_with_callback("click", click_handler.as_ref().unchecked_ref());
        let _ = window
            .add_event_listener_with_callback("keydown", key_handler.as_ref().unchecked_ref());
    }

    click_handler.forget();
    key_handler.forget();
}

pub fn try_resume_audio(apu: &ironboy_core::apu::AudioProcessingUnit) -> bool {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        apu.play();
    }));
    match result {
        Ok(_) => {
            log::info!("Audio context resumed");
            true
        }
        Err(_) => {
            log::error!("Audio resume failed — continuing without audio");
            false
        }
    }
}

pub fn mute_audio(apu: &ironboy_core::apu::AudioProcessingUnit) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        apu.pause();
    }))
    .is_err()
    {
        log::error!("Audio pause failed");
    }
}

pub fn unmute_audio(apu: &ironboy_core::apu::AudioProcessingUnit) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        apu.play();
    }))
    .is_err()
    {
        log::error!("Audio play failed");
    }
}
