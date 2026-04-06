use std::sync::Arc;

use gba_emulator::{
    apu::NUM_SAMPLES,
    cpu::{registers::key_input_register::KeyInputRegister, CPU},
};
use ringbuf::{
    storage::Heap,
    traits::{Consumer, Split},
    wrap::caching::Caching,
    HeapRb, SharedRb,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonEvent {
    A,
    B,
    L,
    R,
    Select,
    Start,
    Up,
    Down,
    Left,
    Right,
}

pub struct GbaEmulator {
    cpu: CPU,
    consumer: Caching<Arc<SharedRb<Heap<f32>>>, false, true>,
}

impl GbaEmulator {
    pub fn new() -> Self {
        let ringbuffer = HeapRb::<f32>::new(NUM_SAMPLES);
        let (producer, consumer) = ringbuffer.split();

        GbaEmulator {
            cpu: CPU::new(producer),
            consumer,
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        self.cpu.load_game(rom.to_vec(), None);
        self.cpu.skip_bios();
    }

    pub fn step_frame(&mut self) {
        while !self.cpu.gpu.frame_finished {
            self.cpu.step();
        }

        if self.cpu.scheduler.cycles >= 0xfff0_0000 {
            let to_subtract = self.cpu.scheduler.rebase_cycles();
            self.cpu.cycles -= to_subtract;
        }

        self.cpu.gpu.frame_finished = false;
    }

    pub fn picture_data(&self) -> &[u8] {
        &self.cpu.gpu.picture.data
    }

    pub fn update_audio(&mut self, left: &mut [f32], right: &mut [f32]) {
        let mut left_index = 0;
        let mut right_index = 0;
        let mut is_left = true;

        for sample in self.consumer.pop_iter() {
            if left_index >= left.len() {
                break;
            }
            if is_left {
                left[left_index] = sample;
                left_index += 1;
            } else {
                right[right_index] = sample;
                right_index += 1;
            }
            is_left = !is_left;
        }
    }

    pub fn update_input(&mut self, button: ButtonEvent, pressed: bool) {
        let mapped = match button {
            ButtonEvent::A => KeyInputRegister::ButtonA,
            ButtonEvent::B => KeyInputRegister::ButtonB,
            ButtonEvent::L => KeyInputRegister::ButtonL,
            ButtonEvent::R => KeyInputRegister::ButtonR,
            ButtonEvent::Select => KeyInputRegister::Select,
            ButtonEvent::Start => KeyInputRegister::Start,
            ButtonEvent::Up => KeyInputRegister::Up,
            ButtonEvent::Down => KeyInputRegister::Down,
            ButtonEvent::Left => KeyInputRegister::Left,
            ButtonEvent::Right => KeyInputRegister::Right,
        };
        self.cpu.key_input.set(mapped, !pressed);
    }

    pub fn screen_width() -> usize {
        240
    }

    pub fn screen_height() -> usize {
        160
    }
}
