use std::error::Error;
use std::ffi::c_void;
use std::io;

use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

pub fn hwnd(window: &Window) -> Result<*mut c_void, Box<dyn Error>> {
    let handle = window.window_handle()?;

    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get() as *mut c_void),
        _ => Err(io::Error::other("the window does not expose a Win32 HWND").into()),
    }
}
