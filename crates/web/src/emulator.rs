use std::cell::RefCell;
use std::rc::Rc;

use ironboy_core::Gameboy;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use crate::input::setup_input;

const CYCLES_PER_FRAME: usize = 17556;
const SCREEN_WIDTH: u32 = 160;
const SCREEN_HEIGHT: u32 = 144;
const RGBA_BUFFER_SIZE: usize = (SCREEN_WIDTH * SCREEN_HEIGHT * 4) as usize;

struct EmulatorState {
    gameboy: Rc<RefCell<Option<Gameboy>>>,
    rgba_buffer: Vec<u8>,
}

impl EmulatorState {
    fn new() -> Self {
        Self {
            gameboy: Rc::new(RefCell::new(None)),
            rgba_buffer: vec![0u8; RGBA_BUFFER_SIZE],
        }
    }

    fn tick_frame(&mut self) {
        if let Ok(mut gb_opt) = self.gameboy.try_borrow_mut() {
            if let Some(gameboy) = gb_opt.as_mut() {
                let mut cycles = 0usize;
                while cycles < CYCLES_PER_FRAME {
                    cycles += gameboy.cycle() as usize;
                }
                self.rgba_buffer.copy_from_slice(&gameboy.mmu.ppu.screen);
            }
        }
    }
}

fn get_2d_context(canvas: &HtmlCanvasElement) -> CanvasRenderingContext2d {
    canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()
        .unwrap()
}

fn render_frame(ctx: &CanvasRenderingContext2d, buffer: &[u8]) {
    let image_data = ImageData::new_with_u8_clamped_array_and_sh(
        wasm_bindgen::Clamped(buffer),
        SCREEN_WIDTH,
        SCREEN_HEIGHT,
    )
    .expect("Failed to create ImageData");
    ctx.put_image_data(&image_data, 0.0, 0.0)
        .expect("Failed to put image data");
}

fn schedule_animation_frame(f: &Closure<dyn FnMut()>) {
    web_sys::window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .unwrap();
}

#[component]
pub fn Emulator() -> impl IntoView {
    let canvas_ref = NodeRef::<html::Canvas>::new();

    Effect::new(move |_| {
        let canvas = match canvas_ref.get() {
            Some(c) => c,
            None => return,
        };
        let canvas_elem: HtmlCanvasElement = canvas.unchecked_into();
        let ctx = get_2d_context(&canvas_elem);

        let state = Rc::new(RefCell::new(EmulatorState::new()));

        let gameboy_ref = state.borrow().gameboy.clone();
        setup_input(gameboy_ref);

        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();

        *g.borrow_mut() = Some(Closure::new(move || {
            {
                let mut s = state.borrow_mut();
                s.tick_frame();
                render_frame(&ctx, &s.rgba_buffer);
            }
            schedule_animation_frame(f.borrow().as_ref().unwrap());
        }));

        schedule_animation_frame(g.borrow().as_ref().unwrap());
    });

    view! {
        <canvas
            node_ref=canvas_ref
            width="160"
            height="144"
            style="image-rendering: pixelated;"
        />
    }
}
