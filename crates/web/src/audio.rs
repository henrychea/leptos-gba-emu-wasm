use crate::gba_wrapper::GbaEmulator;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{AudioContext, AudioContextOptions, AudioProcessingEvent};

pub fn create_audio_context() -> Result<AudioContext, JsValue> {
    let mut opts = AudioContextOptions::new();
    opts.set_sample_rate(44100.0);
    AudioContext::new_with_context_options(&opts)
}

pub fn start_audio(ctx: &AudioContext, emulator: Rc<RefCell<GbaEmulator>>) {
    let script_node = ctx
        .create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(
            4096, 0, 2,
        )
        .unwrap();

    let closure = Closure::wrap(Box::new(move |event: AudioProcessingEvent| {
        let output_buffer = event.output_buffer().unwrap();
        let left_js = output_buffer.get_channel_data(0).unwrap();
        let right_js = output_buffer.get_channel_data(1).unwrap();

        let mut left = vec![0.0f32; left_js.len()];
        let mut right = vec![0.0f32; right_js.len()];

        emulator.borrow_mut().update_audio(&mut left, &mut right);

        output_buffer.copy_to_channel(&mut left, 0).unwrap();
        output_buffer.copy_to_channel(&mut right, 1).unwrap();
    }) as Box<dyn FnMut(AudioProcessingEvent)>);

    script_node.set_onaudioprocess(Some(closure.as_ref().unchecked_ref()));
    closure.forget();

    script_node
        .connect_with_audio_node(&ctx.destination())
        .unwrap();
}

pub fn setup_interaction_listener(ctx: AudioContext, emulator: Rc<RefCell<GbaEmulator>>) {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();

    let ctx = Rc::new(ctx);
    let started = Rc::new(std::cell::Cell::new(false));
    let emulator = Rc::clone(&emulator);

    let closure = Closure::wrap(Box::new(move |_event: web_sys::Event| {
        if started.get() {
            return;
        }
        let _ = ctx.resume();
        start_audio(&ctx, Rc::clone(&emulator));
        started.set(true);
    }) as Box<dyn FnMut(web_sys::Event)>);

    document
        .add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())
        .unwrap();
    closure.forget();
}
