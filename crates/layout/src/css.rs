use taffy::prelude::{
    Dimension, Display, FlexDirection, FlexWrap, LengthPercentage, LengthPercentageAuto,
    Rect, Size, Style,
};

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

impl From<CssLength> for LengthPercentageAuto {
    fn from(value: CssLength) -> Self {
        match value {
            CssLength::Px(value) => Self::length(value),
            CssLength::Percent(value) => Self::percent(value / 100.0),
            CssLength::Auto => Self::auto(),
        }
    }
}

impl CssLength {
    fn to_length_percentage(self) -> LengthPercentage {
        match self {
            Self::Px(value) => LengthPercentage::length(value),
            Self::Percent(value) => LengthPercentage::percent(value / 100.0),
            Self::Auto => LengthPercentage::length(0.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssEdges {
    pub top: CssLength,
    pub right: CssLength,
    pub bottom: CssLength,
    pub left: CssLength,
}

impl Default for CssEdges {
    fn default() -> Self {
        Self {
            top: CssLength::Px(0.0),
            right: CssLength::Px(0.0),
            bottom: CssLength::Px(0.0),
            left: CssLength::Px(0.0),
        }
    }
}

impl CssEdges {
    fn to_margin(self) -> Rect<LengthPercentageAuto> {
        Rect {
            top: self.top.into(),
            right: self.right.into(),
            bottom: self.bottom.into(),
            left: self.left.into(),
        }
    }

    fn to_non_auto(self) -> Rect<LengthPercentage> {
        Rect {
            top: self.top.to_length_percentage(),
            right: self.right.to_length_percentage(),
            bottom: self.bottom.to_length_percentage(),
            left: self.left.to_length_percentage(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedLayoutStyle {
    pub display: CssDisplay,
    pub width: CssLength,
    pub height: CssLength,
    pub flex_direction: FlexDirection,
    pub flex_wrap: FlexWrap,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub margin: CssEdges,
    pub padding: CssEdges,
    pub border: CssEdges,
    pub row_gap: CssLength,
    pub column_gap: CssLength,
}

impl Default for ComputedLayoutStyle {
    fn default() -> Self {
        Self {
            display: CssDisplay::Block,
            width: CssLength::Auto,
            height: CssLength::Auto,
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::NoWrap,
            flex_grow: 0.0,
            flex_shrink: 1.0,
            margin: CssEdges::default(),
            padding: CssEdges::default(),
            border: CssEdges::default(),
            row_gap: CssLength::Px(0.0),
            column_gap: CssLength::Px(0.0),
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
            flex_wrap: self.flex_wrap,
            flex_grow: self.flex_grow.max(0.0),
            flex_shrink: self.flex_shrink.max(0.0),
            margin: self.margin.to_margin(),
            padding: self.padding.to_non_auto(),
            border: self.border.to_non_auto(),
            gap: Size {
                width: self.column_gap.to_length_percentage(),
                height: self.row_gap.to_length_percentage(),
            },
            ..Style::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_box_edges_and_flex_properties() {
        let style = ComputedLayoutStyle {
            display: CssDisplay::Flex,
            flex_wrap: FlexWrap::Wrap,
            flex_grow: 2.0,
            margin: CssEdges {
                top: CssLength::Px(4.0),
                right: CssLength::Percent(10.0),
                ..CssEdges::default()
            },
            padding: CssEdges {
                left: CssLength::Px(12.0),
                ..CssEdges::default()
            },
            column_gap: CssLength::Px(8.0),
            ..ComputedLayoutStyle::default()
        }
        .to_taffy_style();

        assert_eq!(style.display, Display::Flex);
        assert_eq!(style.flex_wrap, FlexWrap::Wrap);
        assert_eq!(style.flex_grow, 2.0);
        assert_eq!(style.padding.left, LengthPercentage::length(12.0));
        assert_eq!(style.gap.width, LengthPercentage::length(8.0));
    }
}
