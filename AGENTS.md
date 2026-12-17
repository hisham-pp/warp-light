# AGENTS.md

This file provides engineering guidance for working in the Warp Light repository.

## Development Commands

### Build and Run
- `cargo run --bin warp-oss --features gui` / `./script/run` - Build and run the GUI desktop app locally
- `./script/run-tui` - Build and run the headless TUI front-end (`crates/warp_tui`)
- `cargo bundle --bin warp-oss` - Bundle the macOS `.app` from `app/`
- `./script/bootstrap` - Platform-specific build and test dependency setup

### Testing
- `cargo nextest run --no-fail-fast --workspace` - Run tests with nextest
- `cargo test --doc` - Run doc tests
- `cargo nextest run -p <package>` - Run tests for an individual package

### Linting and Formatting
- `./script/presubmit` - Run the full local presubmit only when explicitly requested
- `./script/format` - Format Rust code
- `cargo clippy -p <package> --all-targets --tests -- -D warnings` - Run targeted Clippy
- `./script/run-clang-format.py -r --extensions 'c,h,cpp,m' ./crates/warpui/src/ ./app/src/` - Check C/C++/Obj-C formatting
- `./script/run-clang-format.py -i -r --extensions 'c,h,cpp,m' ./crates/warpui/src/ ./app/src/` - Format C/C++/Obj-C code in place
- `find . -name "*.wgsl" -exec wgslfmt --check {} +` - Check WGSL shader formatting
- `find . -name "*.wgsl" -exec wgslfmt {} +` - Format WGSL shaders in place

### Implementation Validation Order
Optimize for fast delivery:

1. While editing, run only the smallest targeted `cargo check` or `cargo nextest` command that gives useful feedback; defer broad checks until after implementation.
2. Once the code and self-review are complete, run the relevant tests and fix the code until they pass.
3. Run the relevant Clippy and other lint, typecheck, or build checks and fix their findings. Return to affected tests only when a fix materially changes behavior.
4. Run every applicable mutating formatter once, after all other code changes are complete.

Run `./script/presubmit` only when explicitly requested.

## Architecture Overview

This is a Rust-based terminal emulator with a custom UI framework called **WarpUI**. It has **two front-ends** that share a common core.

### Front-ends: GUI and TUI

Warp Light has two front-ends that share the `warp_core`/`warpui` Entity/model core (`App`/Entity/`AppContext`, actions, `Appearance`, `FeatureFlag`, logging) while differing in UI framework, rendering, input, and verification:
- **GUI desktop app** — the `app/` crate on the WarpUI pixel/GPU framework (`warpui`, `crates/warpui_core`): `Element`/`View` layout, GPU/WGSL rendering, mouse input, platform bundles. Run with `./script/run`; covered by unit tests and `crates/integration/` (GUI-only).
- **Headless TUI** — the `crates/warp_tui` crate: a console app (run with `./script/run-tui`; no `.app`/GPU) rendered with the parallel cell-grid element library at `crates/warpui_core/src/elements/tui` (the `TuiElement` trait), behind the `tui` cargo feature. Covered by render-to-lines unit tests.

### Key Components

**Shared UI core** (`crates/warpui`, `crates/warpui_core`):
- Entity-Component-Handle pattern: a global `App` object owns all views/models (entities); views hold `ViewHandle<T>` references to other views; `AppContext` provides temporary access to handles during render/events.
- Actions system for event handling.
- `MouseStateHandle` must be created once during view/model construction and referenced/cloned wherever mouse input is tracked (never instantiated inline during render).

**Main app & core libraries**:
- `app/` — Main GUI binary (`terminal/`, `ai/`, `drive/`, `auth/`, `settings/`, `workspace/`, etc.)
- `crates/warp_core/` — Core utilities and platform abstractions
- `crates/warp_tui/` — Headless TUI front-end
- `crates/warp_terminal/` — Terminal emulation and PTY model
- `crates/editor/` — Text editing functionality
- `crates/warpui/` and `crates/warpui_core/` — Custom UI framework (GUI + TUI element libraries)
- `crates/ipc/` — Inter-process communication
- `crates/graphql/` — GraphQL client and schema

### Development Guidelines

**Coding Style Preferences**:
- Avoid unnecessary type annotations, especially in closure params.
- Avoid excessive Rust path qualifiers and place imports at the top of the file (except inside `cfg`-guarded branches).
- If a function takes a context parameter (`AppContext`, `ViewContext`, or `ModelContext`), name it `ctx` and put it last unless there is a trailing closure parameter.
- Remove unused parameters completely rather than prefixing them with `_`.
- Prefer inline format arguments in `println!`, `eprintln!`, `format!`, etc. to satisfy Clippy's `uninlined_format_args` lint.
- Do not pass `Itertools::format` results directly to logging macros (`log::*`, `safe_*`, etc.); materialize with `.join(", ")` first.
- When adding a toggleable setting, add the matching Command Palette enable/disable entry and any required context flags.

**Comments**:
- Keep comments minimalist and focused on **why** (non-obvious rationale, edge cases, third-party workarounds), not **what/how**.
- Keep doc comments concise, avoid duplicating explanations across containers/members/call sites, and do not enumerate callers or past edits.
- Reflow comments to `.rustfmt.toml` width (`max_width = 100`).

**Terminal Model Locking**:
- Be careful with `model.lock()` on `TerminalModel`: never acquire nested locks across a call stack, prefer passing already-locked references down, and keep lock scopes as short as possible.

**Testing**:
- Use `cargo nextest` for parallel test execution.
- Integration tests in `crates/integration/` are GUI-only.
- Place unit tests in separate `${filename}_tests.rs` or `mod_tests.rs` files included at the end of the corresponding module:
  ```rust
  #[cfg(test)]
  #[path = "filename_tests.rs"]
  mod tests;
  ```

**Database & GraphQL**:
- Uses Diesel ORM with SQLite (`crates/persistence/migrations/`, `crates/persistence/src/schema.rs`).
- GraphQL schema lives in `crates/warp_graphql_schema/api/schema.graphql`.

### Feature Flags

- `FeatureFlag` variants live in `crates/warp_core/src/features.rs` (bridged with `crates/warp_features/`).
- Prefer runtime checks (`FeatureFlag::YourFlag.is_enabled()`) over `#[cfg(...)]` directives unless platform/dependency compilation requires `#[cfg]`.

### Exhaustive Matching

Avoid wildcard `_` arms in `match` statements where practical so new enum variants are handled explicitly.
