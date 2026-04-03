mod emulator;
mod input;

use emulator::Emulator;
use leptos::mount::mount_to_body;
use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| {
        view! {
            <h1>"Game Boy Emulator"</h1>
            <Emulator />
        }
    })
}
