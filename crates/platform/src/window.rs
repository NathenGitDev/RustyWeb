use std::error::Error;
use std::io;

use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use crate::{PlatformEvent, WindowConfig};

type EventCallback = dyn FnMut(&Window, PlatformEvent) + 'static;

pub struct WindowHost;

impl WindowHost {
    pub fn run<F>(config: WindowConfig, on_event: F) -> Result<(), Box<dyn Error>>
    where
        F: FnMut(&Window, PlatformEvent) + 'static,
    {
        let event_loop = EventLoop::new()?;
        event_loop.set_control_flow(ControlFlow::Wait);

        let mut app = PlatformApplication {
            config,
            window: None,
            on_event: Box::new(on_event),
            startup_error: None,
        };

        event_loop.run_app(&mut app)?;

        if let Some(message) = app.startup_error {
            return Err(io::Error::other(message).into());
        }

        Ok(())
    }
}

struct PlatformApplication {
    config: WindowConfig,
    window: Option<Window>,
    on_event: Box<EventCallback>,
    startup_error: Option<String>,
}

impl ApplicationHandler for PlatformApplication {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(PhysicalSize::new(
                self.config.width,
                self.config.height,
            ))
            .with_resizable(self.config.resizable);

        match event_loop.create_window(attributes) {
            Ok(window) => {
                let size = window.inner_size();
                let scale_factor = window.scale_factor();

                (self.on_event)(
                    &window,
                    PlatformEvent::Created {
                        width: size.width,
                        height: size.height,
                        scale_factor,
                    },
                );

                window.request_redraw();
                self.window = Some(window);
            }
            Err(error) => {
                self.startup_error = Some(error.to_string());
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.as_ref() else {
            return;
        };

        let platform_event = match event {
            WindowEvent::CloseRequested => {
                (self.on_event)(window, PlatformEvent::CloseRequested);
                event_loop.exit();
                return;
            }
            WindowEvent::Resized(size) => PlatformEvent::Resized {
                width: size.width,
                height: size.height,
            },
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                PlatformEvent::ScaleFactorChanged { scale_factor }
            }
            WindowEvent::Focused(focused) => PlatformEvent::Focused(focused),
            WindowEvent::RedrawRequested => PlatformEvent::RedrawRequested,
            _ => return,
        };

        (self.on_event)(window, platform_event);
    }
}
