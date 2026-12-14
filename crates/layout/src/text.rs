use taffy::prelude::{AvailableSpace, Size};

#[derive(Clone, Debug, PartialEq)]
pub struct TextMeasureRequest {
    pub text: String,
    pub font_size: f32,
    pub line_height: f32,
}

pub trait TextMeasurer {
    fn measure(
        &mut self,
        request: &TextMeasureRequest,
        known_dimensions: Size<Option<f32>>,
        available_space: Size<AvailableSpace>,
    ) -> Size<f32>;
}
