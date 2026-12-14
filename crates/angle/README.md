# ANGLE integration

RustyWeb loads ANGLE's EGL and OpenGL ES libraries dynamically. ANGLE is used for WebGL/OpenGL ES compatibility; it is not the browser's primary 2D renderer.

## Windows backend

Build ANGLE with its D3D11 renderer enabled. ANGLE's Windows D3D backend is D3D11, not D3D12. Keep this device path separate from the planned Skia/D3D12 renderer until an explicit resource-sharing design is implemented.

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

Place the resulting libEGL.dll and libGLESv2.dll together in a runtime directory. Keep any additional runtime DLL dependencies from the same ANGLE build available to the Windows loader.

## Rust loader

The rustyweb-angle crate provides AngleRuntime::load_from_dir to load both DLLs and resolve exported EGL/GLES symbols. It also exposes eglGetProcAddress for extension and implementation-provided entry points.

This is the library-loading layer only. EGL display creation, window-surface creation, context management, swap chains, and WebGL bindings are subsequent integration steps. A native HWND from the platform layer is required before creating a Windows EGL window surface.
