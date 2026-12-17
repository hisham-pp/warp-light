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
- **`script/`** — Build and platform packaging/deployment scripts (Windows installer, macOS DMG/bundle, Linux AppImage/packages)

## Building and Running Locally

Ensure [Git LFS](https://git-lfs.com/), `protoc`, and a Rust toolchain (see `rust-toolchain.toml`) are installed, then run:

```bash
# Build and run the GUI desktop app (uses OSS channel)
cargo run --bin warp-oss --features gui

# Build a release bundle / installer for the current platform
./script/bundle --channel oss
```

## Testing and Linting

```bash
# Run unit tests with cargo-nextest
cargo nextest run --no-fail-fast --workspace

# Run doc tests
cargo test --doc

# Format Rust code
cargo fmt --all

# Run Clippy
cargo clippy --workspace --all-targets --tests -- -D warnings
```

See [AGENTS.md](AGENTS.md) for architecture details, coding conventions, and targeted validation workflows.

## Licensing

- Warp's UI framework crates (`crates/warpui_core` and `crates/warpui`) are licensed under the [MIT license](LICENSE-MIT).
- The rest of the code in this repository is licensed under the [AGPL v3](LICENSE-AGPL).
