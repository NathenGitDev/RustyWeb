# ANGLE integration

RustyWeb uses ANGLE to provide an OpenGL ES 3 context backed by Direct3D 11 on Windows. This is the compatibility path for WebGL-style rendering; it is separate from the browser's planned primary 2D renderer.

## Windows backend

The Rust integration explicitly requests ANGLE's D3D11 renderer through `EGL_ANGLE_platform_angle`. ANGLE's Windows D3D backend is D3D11, not D3D12. Keep this device path separate from the planned Skia/D3D12 renderer until an explicit resource-sharing design is implemented.

## Building ANGLE

ANGLE is a native C++ project and is not built by Cargo. Its standalone build uses Google's depot_tools, GN, Ninja, Python, and a supported Visual Studio C++ toolchain.

A typical checkout/build workflow is:

1. Install the Visual Studio C++ build tools and Windows SDK.
2. Install depot_tools and ensure its commands are on PATH.
3. Clone the ANGLE repository and fetch its dependencies with gclient.
4. Generate a GN build directory with the D3D11 backend enabled.
5. Build the libEGL and libGLESv2 targets with Ninja.

Consult the upstream ANGLE development setup guide for current GN arguments and target names:
https://github.com/google/angle/blob/main/doc/DevSetup.md

Place `libEGL.dll` and `libGLESv2.dll` together in a runtime directory. Keep any additional runtime DLL dependencies from the same ANGLE build available to the Windows loader.

## Runtime integration

`rustyweb-angle` provides:

- `AngleRuntime::load_from_dir` to load ANGLE's EGL and GLES DLLs.
- `AngleContext::new` to request a D3D11 EGL display, initialize EGL, choose a window-compatible ES3 config, create a Win32 window surface, and create an ES3 context.
- `make_current`, `resize`, `clear`, and `present` for the basic frame lifecycle.
- RAII cleanup for the EGL context, surface, and display.

The `rustyweb-platform` crate exposes `hwnd(&Window)`. The `rustyweb-renderer` crate combines that handle with ANGLE and provides a small `WindowRenderer` lifecycle wrapper.

A minimal integration example is available at `crates/renderer/examples/window.rs`. It expects ANGLE's runtime DLLs in `runtime/angle` relative to the process working directory.

## Current scope

This is the first working layer of the renderer integration, not a complete browser renderer. It creates an EGL context and clears/presents a frame. WebGL bindings, shader/program management, GPU resource ownership, device-loss recovery, and sharing resources with a future D3D12 renderer are not implemented yet.
