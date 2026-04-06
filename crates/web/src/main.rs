mod audio;
mod emulator;
mod input;
mod rom_loader;

use emulator::Emulator;
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use leptos::task::spawn_local;
use rom_loader::RomLoader;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

async fn fetch_demo_rom() -> Result<Vec<u8>, String> {
    let window = web_sys::window().ok_or("No window")?;
    let resp_value = JsFuture::from(window.fetch_with_str("/assets/demo.gb"))
        .await
        .map_err(|_| "Fetch failed")?;
    let resp: Response = resp_value
        .dyn_into()
        .map_err(|_| "Response conversion failed")?;
    let array_buffer = resp
        .array_buffer()
        .map_err(|_| "array_buffer failed")?;
    let array_buffer_value = JsFuture::from(array_buffer)
        .await
        .map_err(|_| "array_buffer promise failed")?;
    let uint8_array = js_sys::Uint8Array::new(&array_buffer_value);
    Ok(uint8_array.to_vec())
}

fn main() {
    console_error_panic_hook::set_once();
    console_log::init_with_level(log::Level::Info).expect("Failed to initialize logger");
    mount_to_body(|| {
        let (rom_data, set_rom_data) = signal(None::<Vec<u8>>);
        let (is_loading, set_is_loading) = signal(true);

        let on_rom_load = Callback::new(move |data: Vec<u8>| {
            set_rom_data.set(Some(data));
        });

        Effect::new(move |_| {
            spawn_local(async move {
                match fetch_demo_rom().await {
                    Ok(bytes) => {
                        log::info!("Demo ROM loaded: {} bytes", bytes.len());
                        set_rom_data.set(Some(bytes));
                    }
                    Err(e) => {
                        log::warn!("Failed to load demo ROM: {}", e);
                    }
                }
                set_is_loading.set(false);
            });
        });

        view! {
            <div class="app-container">
                <h1 class="retro-title">"Game Boy Emulator"</h1>
                <Show
                    when=move || rom_data.get().is_some()
                    fallback=move || view! {
                        <Show
                            when=move || is_loading.get()
                            fallback=move || view! { <RomLoader on_load=on_rom_load /> }
                        >
                            <div class="loading-indicator">
                                <p>"Loading demo ROM..."</p>
                            </div>
                        </Show>
                    }
                >
                    <div class="emulator-wrapper">
                        <Emulator rom_data />
                        <button
                            class="load-rom-button"
                            on:click=move |_| {
                                set_rom_data.set(None);
                                set_is_loading.set(false);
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
