# Cinejoy Desktop

A lightweight native desktop application wrapping [Cinejoy](https://cinejoy.pk/) built with Rust, **Tao** (window management), and **Wry** (native WebKitGTK webview).

## Features
- **Native In-Page Player Maximization**: Preserves all custom website controls, subtitle resizing, and subtitle delay sync options even when maximized.
- **Autoplay & Streaming**: Video and media streams play without browser permission blocks.
- **Desktop Chrome User-Agent**: Prevents DDoS-Guard / anti-bot challenges from interrupting streaming.
- **Keyboard Shortcuts**:
  - `F11`: Toggle Fullscreen (Website Player)
  - `Esc`: Exit Fullscreen
  - `F5` / `Ctrl + R`: Reload page
  - `Alt + Left Arrow`: History Back
  - `Alt + Right Arrow`: History Forward
- **CLI Search**: Launch directly to movie search with `--search <query>`:
  ```bash
  cinejoy-desktop --search "avengers"
  ```

## Building from Source

### Prerequisites (Arch / Manjaro / Fedora / Ubuntu)
- Rust toolchain (`cargo`, `rustc`)
- WebKitGTK & GTK3 development packages (`webkit2gtk-4.1` / `gtk3`)
- `appimagetool` (only if creating the AppImage)

### Compile
```bash
cargo build --release
```
The binary will be generated at `target/release/cinejoy-desktop`.

### Build AppImage
```bash
./build-appimage.sh
```
This produces `Cinejoy-x86_64.AppImage`.
