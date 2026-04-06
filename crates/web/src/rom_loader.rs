use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{DragEvent, Event, File, FileReader, HtmlInputElement};

#[component]
pub fn RomLoader(on_load: Callback<Vec<u8>>) -> impl IntoView {
    let (is_dragging, set_is_dragging) = signal(false);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();

    let read_file = move |file: File| {
        let reader = FileReader::new().unwrap();
        let reader_clone = reader.clone();

        let on_load_clone = on_load.clone();
        let onloadend = Closure::wrap(Box::new(move |_: Event| {
            if let Ok(result) = reader_clone.result() {
                let array = js_sys::Uint8Array::new(&result);
                let rom_data = array.to_vec();
                on_load_clone.run(rom_data);
            }
        }) as Box<dyn FnMut(_)>);

        reader.set_onloadend(Some(onloadend.as_ref().unchecked_ref()));
        onloadend.forget();

        reader.read_as_array_buffer(&file).unwrap();
    };

    let on_file_change = move |ev: Event| {
        let input: HtmlInputElement = ev.target().unwrap().unchecked_into();
        if let Some(files) = input.files() {
            if let Some(file) = files.item(0) {
                read_file(file);
            }
        }
    };

    let on_drop = move |ev: DragEvent| {
        ev.prevent_default();
        set_is_dragging.set(false);

        if let Some(data_transfer) = ev.data_transfer() {
            if let Some(files) = data_transfer.files() {
                if let Some(file) = files.item(0) {
                    if file.name().ends_with(".gb") {
                        read_file(file);
                    }
                }
            }
        }
    };

    let on_dragover = move |ev: DragEvent| {
        ev.prevent_default();
        set_is_dragging.set(true);
    };

    let on_dragenter = move |ev: DragEvent| {
        ev.prevent_default();
        set_is_dragging.set(true);
    };

    let on_dragleave = move |ev: DragEvent| {
        ev.prevent_default();
        set_is_dragging.set(false);
    };

    let on_click_zone = move |_| {
        if let Some(input) = file_input_ref.get() {
            let _ = input.click();
        }
    };

    view! {
        <div
            class="rom-loader"
            class:dragging=move || is_dragging.get()
            on:drop=on_drop
            on:dragover=on_dragover
            on:dragenter=on_dragenter
            on:dragleave=on_dragleave
            on:click=on_click_zone
        >
            <div class="upload-prompt">
                <p class="upload-title">"Load a Game Boy ROM"</p>
                <p class="upload-instructions">
                    {move || if is_dragging.get() {
                        "Drop your .gb ROM here"
                    } else {
                        "Drop a .gb ROM here or click to select"
                    }}
                </p>
            </div>
            <input
                node_ref=file_input_ref
                type="file"
                accept=".gb"
                on:change=on_file_change
                style="display: none;"
            />
        </div>
    }
}
