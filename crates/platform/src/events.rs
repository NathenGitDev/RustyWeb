#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlatformEvent {
    Created {
        width: u32,
        height: u32,
        scale_factor: f64,
    },
    CloseRequested,
    Resized {
        width: u32,
        height: u32,
    },
    ScaleFactorChanged {
        scale_factor: f64,
    },
    Focused(bool),
    RedrawRequested,
}
