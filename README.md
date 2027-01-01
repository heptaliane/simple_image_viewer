# Simple Image Viewer

A lightweight desktop image viewer built with **Tauri 2**, **Yew**, and Rust. The Yew frontend runs as WebAssembly and communicates with the Tauri backend through Tauri's event API.

## Features

- Open an image file or a directory as the starting point.
- Navigate files in sorted order, moving through child directories when reaching the end of a directory.
- Navigate directories independently.
- Customize keyboard bindings with a JSON configuration file.
- Use the same Rust data types for frontend/backend events and configuration.

## Requirements

- Rust stable and Cargo
- The `wasm32-unknown-unknown` Rust target
- Trunk
- Tauri 2's platform prerequisites (WebView and system libraries); see the [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/)

Install the Rust target and frontend/build tools:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
cargo install tauri-cli --version '^2'
```

## Run in development

Pass an image file or directory as the required first application argument. The second `--` separates Cargo runner arguments from application arguments:

```sh
cargo tauri dev -- -- /path/to/image-or-directory
```

To use a custom configuration file, pass `-c`:

```sh
cargo tauri dev -- -- /path/to/image-or-directory -c /path/to/viewer-config.json
```

The default configuration path is `config.json` in the application's current working directory. If the file does not exist, the application creates it with the default key bindings.

## Keyboard controls

The default controls use the following keys (each row lists alternatives):

| Action | Keys |
| --- | --- |
| Next image | `D`, `L`, `→` |
| Previous image | `A`, `H`, `←` |
| Next directory | `S`, `J`, `↓` |
| Previous directory | `W`, `K`, `↑` |

Bindings match `KeyboardEvent.code` values, such as `KeyD` and `ArrowRight`.

## Configuration

The configuration file contains a `keymap` object. Its keys are the action names below, and each value is an array of `KeyboardEvent.code` strings:

```json
{
  "keymap": {
    "NextImage": ["KeyD", "ArrowRight"],
    "PrevImage": ["KeyA", "ArrowLeft"],
    "NextDirectory": ["KeyS", "ArrowDown"],
    "PrevDirectory": ["KeyW", "ArrowUp"]
  }
}
```

## Build

Build a distributable desktop application with:

```sh
cargo tauri build
```

The Tauri build configuration runs `trunk build` for the Yew frontend before packaging the application.

## Workspace layout

- `tauri/` — Tauri application, CLI integration, file/directory navigation, and configuration persistence.
- `yew/` — Yew/WebAssembly UI and Tauri event bindings.
- `shared/` — Rust types shared by the desktop backend and frontend.

## License

See [LICENSE](LICENSE).
