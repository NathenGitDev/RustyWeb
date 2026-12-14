#[derive(Clone, Debug)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "RustyWeb".to_owned(),
            width: 1280,
            height: 800,
            resizable: true,
        }
    }
}
