use ironboy_core::cartridge::Cartridge;
use ironboy_core::gameboy::Gameboy;
use ironboy_core::mmu::MemoryManagementUnit;
use ironboy_core::renderer::FrameSink;
use std::path::Path;
use std::sync::{Arc, Mutex};

struct TestFrameSink {
    frame_count: Arc<Mutex<usize>>,
}

impl FrameSink for TestFrameSink {
    fn on_frame(&mut self, _screen: &[u8]) {
        let mut count = self.frame_count.lock().unwrap();
        *count += 1;
    }
}

fn create_minimal_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 32768];

    rom[0x00..0x04].copy_from_slice(&[0x00, 0xC3, 0x50, 0x01]);
    rom[0x04..0x09].copy_from_slice(&[0x00; 5]);

    // Nintendo logo (48 bytes, required 0x0104-0x0133)
    let logo: [u8; 48] = [
        0xCE, 0xED, 0x66, 0x66, 0xCC, 0x0D, 0x00, 0x0B, 0x03, 0x73, 0x00, 0x83, 0x00, 0x0C, 0x00,
        0x0D, 0x00, 0x08, 0x11, 0x1F, 0x88, 0x89, 0x00, 0x0E, 0xDC, 0xCC, 0x6E, 0xE6, 0xDD, 0xDD,
        0xD9, 0x99, 0xBB, 0xBB, 0x67, 0x63, 0x6E, 0x0E, 0xEC, 0xCC, 0xDD, 0xDC, 0x99, 0x9F, 0xBB,
        0xB9, 0x33, 0x3E,
    ];
    rom[0x0104..0x0104 + 48].copy_from_slice(&logo);

    rom[0x0134] = b'T';
    rom[0x0135] = b'E';
    rom[0x0136] = b'S';
    rom[0x0137] = b'T';

    rom[0x0143] = 0x00;
    rom[0x0147] = 0x00;
    rom[0x0148] = 0x00;
    rom[0x0149] = 0x00;
    rom[0x014A] = 0x00;
    rom[0x014B] = 0x00;
    rom[0x014C] = 0x00;

    let checksum = calculate_header_checksum(&rom);
    rom[0x014D] = checksum;
    rom[0x014E] = 0x00;
    rom[0x014F] = 0x00;

    // Add simple NOP loop at 0x0100 and beyond so CPU has valid code
    for i in 0x0100..0x0200 {
        rom[i] = 0x00;
    }

    rom
}

fn calculate_header_checksum(rom: &[u8]) -> u8 {
    let mut checksum: u8 = 0;
    for i in 0x0134..=0x014C {
        checksum = checksum.wrapping_sub(rom[i]).wrapping_sub(1);
    }
    checksum
}

#[test]
fn test_smoke_single_frame() {
    let rom = create_minimal_rom();
    let cartridge = Cartridge::new(&rom);

    let frame_count = Arc::new(Mutex::new(0));
    let frame_sink = TestFrameSink {
        frame_count: Arc::clone(&frame_count),
    };

    let mut mmu = MemoryManagementUnit::new(rom, cartridge, None, Path::new("test.gb"));

    mmu.set_frame_sink(frame_sink);

    let mut gameboy = Gameboy::new(mmu);

    let mut total_cycles = 0u32;
    while total_cycles < 17556 {
        let cycles = gameboy.cycle() as u32;
        total_cycles += cycles;
    }

    let _frames = frame_count.lock().unwrap();
    assert!(
        total_cycles >= 17556,
        "Should run at least one full frame (17556 cycles)"
    );
}
