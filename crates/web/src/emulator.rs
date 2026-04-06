use crate::audio;
use crate::controls_legend::ControlsLegend;
use crate::gba_wrapper::GbaEmulator;
use crate::input;
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    web_sys::window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("should register rAF callback");
}

#[component]
pub fn Emulator(rom_data: Signal<Option<Vec<u8>>>) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();

    Effect::new(move |_| {
        let data = rom_data.get();
        let Some(rom) = data else { return };

        let canvas = match canvas_ref.get() {
            Some(c) => c,
            None => return,
        };

        let canvas: HtmlCanvasElement = canvas.unchecked_into();
        let ctx = canvas
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();

        let mut emulator = GbaEmulator::new();
        emulator.load_rom(&rom);
        let emulator = Rc::new(RefCell::new(emulator));

        input::setup_keyboard_listeners(emulator.clone());

        match audio::create_audio_context() {
            Ok(ctx) => {
                audio::setup_interaction_listener(ctx, emulator.clone());
            }
            Err(e) => {
                log::error!("Failed to create AudioContext: {:?}", e);
            }
        }

        let f = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
        let g = f.clone();

        *g.borrow_mut() = Some(Closure::wrap(Box::new(move || {
            emulator.borrow_mut().step_frame();

            let pixel_data = emulator.borrow().picture_data().to_vec();
            let image_data = ImageData::new_with_u8_clamped_array_and_sh(
                wasm_bindgen::Clamped(&pixel_data[..]),
                240,
                160,
            )
            .unwrap();
            ctx.put_image_data(&image_data, 0.0, 0.0).unwrap();

            request_animation_frame(f.borrow().as_ref().unwrap());
        }) as Box<dyn FnMut()>));

        request_animation_frame(g.borrow().as_ref().unwrap());
    });

    view! {
        <div class="emulator-container">
            <div class="screen-container">
                <canvas
                    node_ref=canvas_ref
                    width="240"
                    height="160"
                    style="image-rendering: pixelated;"
                />
            </div>
            <ControlsLegend />
        </div>
    }
}
