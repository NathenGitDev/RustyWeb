use rustyweb_platform::{PlatformEvent, WindowConfig, WindowHost};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    WindowHost::run(WindowConfig::default(), |_window, event| {
        match event {
            PlatformEvent::Created { width, height, scale_factor } => {
                println!("RustyWeb window created: {width}x{height} at {scale_factor}x DPI");
            }
            PlatformEvent::Resized { width, height } => {
                println!("Window resized: {width}x{height}");
            }
            PlatformEvent::Focused(focused) => {
                println!("Window focused: {focused}");
            }
            PlatformEvent::CloseRequested => {
                println!("Window close requested");
            }
            PlatformEvent::ScaleFactorChanged { scale_factor } => {
                println!("Scale factor changed: {scale_factor}");
            }
            PlatformEvent::RedrawRequested => {}
        }
    })
}
