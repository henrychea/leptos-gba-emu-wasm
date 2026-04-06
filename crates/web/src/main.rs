mod audio;
mod controls_legend;
mod emulator;
pub mod gba_wrapper;
mod input;
mod rom_loader;

use emulator::Emulator;
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use rom_loader::RomLoader;

fn main() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Info).expect("Failed to initialize logger");
    mount_to_body(|| {
        let (rom_data, set_rom_data) = signal(None::<Vec<u8>>);

        let on_rom_load = Callback::new(move |data: Vec<u8>| {
            set_rom_data.set(Some(data));
        });

        view! {
            <div class="app-container">
                <h1 class="retro-title">"Game Boy Emulator"</h1>
                <Show
                    when=move || rom_data.get().is_some()
                    fallback=move || view! { <RomLoader on_load=on_rom_load /> }
                >
                    <div class="emulator-wrapper">
                        <Emulator rom_data=rom_data.into() />
                        <button
                            class="load-rom-button"
                            on:click=move |_| {
                                set_rom_data.set(None);
                            }
                        >
                            "Load Different ROM"
                        </button>
                    </div>
                </Show>
            </div>
        }
    })
}
