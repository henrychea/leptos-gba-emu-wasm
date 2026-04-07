# GBA Emulator (Leptos + WASM)

A Game Boy Advance emulator running in the browser, built with [Leptos](https://leptos.dev/) and WebAssembly.

## Credits

The emulation core (`crates/gba-core/`) is vendored from [annethereshewent/gba-plus](https://github.com/annethereshewent/gba-plus).

## Building

```sh
# Install dependencies
rustup target add wasm32-unknown-unknown
cargo install trunk

# Dev server
trunk serve

# Release build
trunk build --release
```

## Controls

| Key | GBA Button |
|-----|-----------|
| X | A |
| Z | B |
| A | L |
| S | R |
| Enter | Start |
| Backspace | Select |
| Arrow Keys | D-Pad |
