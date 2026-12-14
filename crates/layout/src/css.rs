use taffy::prelude::{Dimension, Display, FlexDirection, Size, Style};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CssDisplay {
    #[default]
    Block,
    Flex,
    Grid,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum CssLength {
    Px(f32),
    Percent(f32),
    #[default]
    Auto,
}

impl From<CssLength> for Dimension {
    fn from(value: CssLength) -> Self {
        match value {
            CssLength::Px(value) => Self::length(value),
            CssLength::Percent(value) => Self::percent(value / 100.0),
            CssLength::Auto => Self::auto(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedLayoutStyle {
    pub display: CssDisplay,
    pub width: CssLength,
    pub height: CssLength,
    pub flex_direction: FlexDirection,
}

impl Default for ComputedLayoutStyle {
    fn default() -> Self {
        Self {
            display: CssDisplay::Block,
            width: CssLength::Auto,
            height: CssLength::Auto,
            flex_direction: FlexDirection::Row,
        }
    }
}

impl ComputedLayoutStyle {
    pub fn to_taffy_style(self) -> Style {
        let display = match self.display {
            CssDisplay::Block => Display::Block,
            CssDisplay::Flex => Display::Flex,
            CssDisplay::Grid => Display::Grid,
            CssDisplay::None => Display::None,
        };

        Style {
            display,
            size: Size {
                width: self.width.into(),
                height: self.height.into(),
            },
            flex_direction: self.flex_direction,
            ..Style::default()
        }
    }
}
