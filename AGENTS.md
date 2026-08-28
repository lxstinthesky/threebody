# AGENTS.md

## Project Overview
A Rust-based N-Body simulator that outputs raw video frames to `stdout`, which are then piped into `mpv` for rendering.

## Development Environment & Entrypoints
- **Nix**: Use `nix build` for a clean build or shell via `shell.nix`. 
- **Rust**: Standard cargo workflows (`cargo build`).
- **Execution**: The primary entrypoint is the `threebody` binary, which pipes to `mpv` with specific demuxer flags for raw video (1920x1080, RGBA, 60fps).

## Command Shortcuts & Order
- To run the simulation with rendering: Use the shell application defined in `default.nix`.
- Verification flow: Ensure dependencies (`nalgebra`, `rand`) are correct -> `cargo check` or `nix build` -> pipe to player.

## Key Constraints & Quirks
- **Rendering Pipeline**: The binary outputs raw pixels directly to stdout. 
- **Simulation Logic**: Uses a Velocity Verlet algorithm for N-body physics.
- **Dependencies**: Requires `mpv` on the host system for visualization.
- **Nix Environment**: `shell.nix` sets `RUST_SRC_PATH` specifically to handle NixOS's rust source handling.

## Contextual References
- Simulation Loop & Physics: `src/main.rs`
- Body properties and acceleration: `src/body.rs`
- Framebuffer and trail drawing: `src/render.rs`
