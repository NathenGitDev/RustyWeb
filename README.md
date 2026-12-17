# RustyWeb

RustyWeb is an experimental Windows-first browser engine project written in Rust.

## Workspace

- `crates/platform` — native window lifecycle and platform events, currently using winit.
- `crates/angle` — ANGLE DLL loading and EGL context creation with the D3D11 backend.
- `crates/renderer` — window renderer lifecycle that connects the platform window to ANGLE.
- `crates/layout` — Taffy-backed block, Flexbox, and Grid layout plus initial text-measurement and inline-formatting interfaces.

## Windows build

Install the Rust stable toolchain and the Visual Studio C++ build tools.

Check and test the workspace:

```powershell
cargo check --workspace --all-targets
cargo test --workspace --all-targets
```

## ANGLE runtime

ANGLE is built separately from Cargo. Place the matching `libEGL.dll` and `libGLESv2.dll` files, plus any runtime dependencies, in `runtime/angle`.

Run the basic window-rendering example from the repository root:

```powershell
cargo run -p rustyweb-renderer --example window
```

The example creates an ES3 context using ANGLE's D3D11 backend and clears/presents a frame.

## Current scope

This repository is an early engine foundation, not yet a complete browser. The current renderer does not implement WebGL bindings, shader management, DOM painting, or D3D12 resource sharing. The layout crate does not yet implement full browser inline formatting, tables, or a DOM/style-tree adapter. Text shaping and measurement still need to be connected to a real font stack such as HarfBuzz.
