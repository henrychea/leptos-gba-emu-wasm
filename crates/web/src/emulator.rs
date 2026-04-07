use crate::audio;
use crate::controls_legend::ControlsLegend;
use crate::gba_wrapper::GbaEmulator;
use crate::input;
use leptos::prelude::*;
use leptos::reactive::owner::on_cleanup;
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

const FPS_INTERVAL: f64 = 1000.0 / 60.0;

fn request_animation_frame(f: &Closure<dyn FnMut(f64)>) -> i32 {
    web_sys::window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .unwrap()
}

#[component]
pub fn Emulator(rom_data: Signal<Option<Vec<u8>>>, on_reset: Callback<()>) -> impl IntoView {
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

        let previous_time = Rc::new(Cell::new(0.0f64));
        let raf_id = Rc::new(Cell::new(0i32));

        let f = Rc::new(RefCell::new(None::<Closure<dyn FnMut(f64)>>));
        let g = f.clone();

        *g.borrow_mut() = Some(Closure::wrap(Box::new({
            let emulator = emulator.clone();
            let previous_time = previous_time.clone();
            let raf_id = raf_id.clone();
            move |time: f64| {
                let diff = time - previous_time.get();
                if diff >= FPS_INTERVAL || previous_time.get() == 0.0 {
                    previous_time.set(time - (diff % FPS_INTERVAL));

                    emulator.borrow_mut().step_frame();

                    let emu = emulator.borrow();
                    let image_data = ImageData::new_with_u8_clamped_array_and_sh(
                        wasm_bindgen::Clamped(emu.picture_data()),
                        240,
                        160,
                    )
                    .unwrap();
                    ctx.put_image_data(&image_data, 0.0, 0.0).unwrap();
                    drop(emu);
                }

                let id = request_animation_frame(f.borrow().as_ref().unwrap());
                raf_id.set(id);
            }
        }) as Box<dyn FnMut(f64)>));

        let id = request_animation_frame(g.borrow().as_ref().unwrap());
        raf_id.set(id);

        on_cleanup({
            let raf_id = SendWrapper::new(raf_id.clone());
            move || {
                let id = raf_id.get();
                if id != 0 {
                    web_sys::window().unwrap().cancel_animation_frame(id).ok();
                }
            }
        });
    });

    view! {
        <div class="emulator-layout">
            <div class="screen-container">
                <canvas
                    node_ref=canvas_ref
                    width="240"
                    height="160"
                    style="image-rendering: pixelated;"
                />
            </div>
            <div class="sidebar">
                <ControlsLegend />
                <button
                    class="load-rom-button"
                    on:click=move |_| {
                        on_reset.run(());
                    }
                >
                    "Load Different ROM"
                </button>
            </div>
        </div>
    }
}
