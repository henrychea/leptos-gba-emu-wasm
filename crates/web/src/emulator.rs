use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use ironboy_core::{Cartridge, Gameboy, MemoryManagementUnit};
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use crate::audio;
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
    fn new(gameboy: Rc<RefCell<Option<Gameboy>>>) -> Self {
        Self {
            gameboy,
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
pub fn Emulator(rom_data: ReadSignal<Option<Vec<u8>>>) -> impl IntoView {
    let canvas_ref = NodeRef::<html::Canvas>::new();
    let has_interacted = RwSignal::new(false);
    let is_muted = RwSignal::new(false);
    let gameboy_rc: Rc<RefCell<Option<Gameboy>>> = Rc::new(RefCell::new(None));

    audio::setup_interaction_listener(move || {
        has_interacted.set(true);
    });

    let gb_for_rom_effect = gameboy_rc.clone();
    Effect::new(move |_| {
        let rom_bytes = match rom_data.get() {
            Some(bytes) => bytes,
            None => return,
        };

        let canvas = match canvas_ref.get() {
            Some(c) => c,
            None => return,
        };
        let canvas_elem: HtmlCanvasElement = canvas.unchecked_into();
        let ctx = get_2d_context(&canvas_elem);

        let cartridge = Cartridge::new(&rom_bytes);
        let rom_path = Path::new("rom.gb");
        let mmu = MemoryManagementUnit::new(rom_bytes, cartridge, None, rom_path);
        let gameboy = Gameboy::new(mmu);

        *gb_for_rom_effect.borrow_mut() = Some(gameboy);

        setup_input(gb_for_rom_effect.clone());

        if has_interacted.get_untracked() && !is_muted.get_untracked() {
            if let Ok(gb_opt) = gb_for_rom_effect.try_borrow() {
                if let Some(gb) = gb_opt.as_ref() {
                    audio::try_resume_audio(&gb.mmu.apu);
                }
            }
        }

        let state = Rc::new(RefCell::new(EmulatorState::new(gb_for_rom_effect.clone())));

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

    let gb_for_interaction = gameboy_rc.clone();
    Effect::new(move |_| {
        if has_interacted.get() && !is_muted.get_untracked() {
            if let Ok(gb_opt) = gb_for_interaction.try_borrow() {
                if let Some(gb) = gb_opt.as_ref() {
                    audio::try_resume_audio(&gb.mmu.apu);
                }
            }
        }
    });

    let gb_for_mute = gameboy_rc.clone();
    let on_mute_toggle = move |_| {
        let currently_muted = is_muted.get_untracked();
        is_muted.set(!currently_muted);

        if let Ok(gb_opt) = gb_for_mute.try_borrow() {
            if let Some(gb) = gb_opt.as_ref() {
                if currently_muted {
                    audio::unmute_audio(&gb.mmu.apu);
                } else {
                    audio::mute_audio(&gb.mmu.apu);
                }
            }
        }
    };

    view! {
        <div class="bezel">
            <div class="screen-container">
                <canvas
                    node_ref=canvas_ref
                    width="160"
                    height="144"
                    style="image-rendering: pixelated;"
                />
            </div>
            <div class="audio-controls">
                <Show
                    when=move || !has_interacted.get()
                    fallback=|| ()
                >
                    <span class="audio-hint">"▶ Click to enable audio"</span>
                </Show>
                <button class="audio-toggle" on:click=on_mute_toggle>
                    {move || if is_muted.get() { "🔇" } else { "🔊" }}
                </button>
            </div>
        </div>
    }
}
