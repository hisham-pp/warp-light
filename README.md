# Warp Light

> Warp Light — a lightweight fork of Warp, born out of the terminal.

Warp Light is a standalone, streamlined fork of the open-source Warp terminal client, focused on removing cloud/enterprise bloat while keeping a fast, local-first terminal experience across desktop and TUI surfaces.

## Repository Overview

- **`app/`** — Desktop GUI application built on WarpUI (`warp-oss` binary, `gui` feature)
- **`crates/warp_tui/`** — Headless terminal UI front-end (`warp-tui-oss`)
- **`crates/warpui/` & `crates/warpui_core/`** — Custom GPU-accelerated UI framework and TUI cell-grid element library
- **`crates/warp_core/` & `crates/warp_terminal/`** — Terminal emulation, platform abstractions, and core utilities
- **`crates/editor/`** — Text input and editor components
- **`crates/persistence/`** — SQLite persistence via Diesel ORM
- **`script/`** — Cross-platform bootstrap, run, bundling, formatting, and lint scripts (Windows, macOS, Linux, WASM)

## Building and Running Locally

Ensure [Git LFS](https://git-lfs.com/) and a Rust toolchain (see `rust-toolchain.toml`) are installed, then run:

```bash
# Install platform build and test dependencies (Linux/macOS/Windows)
./script/bootstrap

# Build and run the GUI desktop app (uses OSS channel)
./script/run
# or directly with Cargo:
cargo run --bin warp-oss --features gui

# Build and run the headless TUI front-end
./script/run-tui
```

On Windows PowerShell, you can also run `.\script\windows\bootstrap.ps1` to set up Visual Studio Build Tools, LLVM/libclang, CMake, Protobuf, `jq`, and Inno Setup.

## Testing and Linting

```bash
# Run unit tests with cargo-nextest
cargo nextest run --no-fail-fast --workspace

# Run doc tests
cargo test --doc

# Format Rust code
./script/format

# Run full lint, formatting, and test suite
./script/presubmit
```

See [AGENTS.md](AGENTS.md) for architecture details, coding conventions, and targeted validation workflows.

## Licensing

- Warp's UI framework crates (`crates/warpui_core` and `crates/warpui`) are licensed under the [MIT license](LICENSE-MIT).
- The rest of the code in this repository is licensed under the [AGPL v3](LICENSE-AGPL).
