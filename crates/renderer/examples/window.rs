use rustyweb_platform::{PlatformEvent, WindowConfig, WindowHost};
use rustyweb_renderer::WindowRenderer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut renderer: Option<WindowRenderer> = None;

    WindowHost::run(WindowConfig::default(), move |window, event| {
        match event {
            PlatformEvent::Created { .. } => {
                match WindowRenderer::new(window, "runtime/angle") {
                    Ok(instance) => {
                        renderer = Some(instance);
                        window.request_redraw();
                    }
                    Err(error) => eprintln!("Renderer initialization failed: {error}"),
                }
            }
            PlatformEvent::Resized { width, height } => {
                if let Some(renderer) = renderer.as_mut() {
                    if let Err(error) = renderer.resize(width, height) {
                        eprintln!("Renderer resize failed: {error}");
                    }
                }
                window.request_redraw();
            }
            PlatformEvent::ScaleFactorChanged { .. } => {
                let size = window.inner_size();
                if let Some(renderer) = renderer.as_mut() {
                    if let Err(error) = renderer.resize(size.width, size.height) {
                        eprintln!("DPI resize failed: {error}");
                    }
                }
                window.request_redraw();
            }
            PlatformEvent::RedrawRequested => {
                if let Some(renderer) = renderer.as_ref() {
                    if let Err(error) = renderer.render() {
                        eprintln!("Frame rendering failed: {error}");
                    }
                }
            }
            _ => {}
        }
    })?;

    Ok(())
}
