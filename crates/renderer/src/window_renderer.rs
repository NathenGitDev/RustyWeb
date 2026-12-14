use std::error::Error;
use std::path::Path;

use rustyweb_angle::{AngleContext, AngleRuntime};
use rustyweb_platform::hwnd;
use winit::window::Window;

pub struct WindowRenderer {
    context: AngleContext,
}

impl WindowRenderer {
    pub fn new(
        window: &Window,
        angle_directory: impl AsRef<Path>,
    ) -> Result<Self, Box<dyn Error>> {
        let size = window.inner_size();
        let native_handle = hwnd(window)?;
        let runtime = AngleRuntime::load_from_dir(angle_directory)?;
        let context = AngleContext::new(runtime, native_handle, size.width, size.height)?;

        Ok(Self { context })
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), Box<dyn Error>> {
        self.context.resize(width, height)
    }

    pub fn render(&self) -> Result<(), Box<dyn Error>> {
        self.context.clear(0.075, 0.09, 0.12, 1.0)?;
        self.context.present()
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.context.dimensions()
    }
}
