mod css;
mod inline;
mod text;

use std::error::Error;

use taffy::prelude::{AvailableSpace, Size, Style, TaffyTree};
use taffy::tree::NodeId;

pub use css::{ComputedLayoutStyle, CssDisplay, CssEdges, CssLength};
pub use inline::{InlineFormatter, InlineFragment, InlineItem, LineBox};
pub use text::{TextMeasureRequest, TextMeasurer};
pub use taffy::prelude::{
    Dimension, Display, FlexDirection, FlexWrap, Size as LayoutSize, Style as TaffyStyle,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub struct LayoutEngine {
    tree: TaffyTree<Option<TextMeasureRequest>>,
}

impl Default for LayoutEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutEngine {
    pub fn new() -> Self {
        Self { tree: TaffyTree::new() }
    }

    pub fn create_leaf(&mut self, style: Style) -> Result<NodeId, Box<dyn Error>> {
        Ok(self.tree.new_leaf_with_context(style, None)?)
    }

    pub fn create_text_leaf(
        &mut self,
        style: Style,
        request: TextMeasureRequest,
    ) -> Result<NodeId, Box<dyn Error>> {
        Ok(self.tree.new_leaf_with_context(style, Some(request))?)
    }

    pub fn create_container(
        &mut self,
        style: Style,
        children: &[NodeId],
    ) -> Result<NodeId, Box<dyn Error>> {
        Ok(self.tree.new_with_children(style, children)?)
    }

    pub fn set_style(&mut self, node: NodeId, style: Style) -> Result<(), Box<dyn Error>> {
        self.tree.set_style(node, style)?;
        Ok(())
    }

    pub fn compute(
        &mut self,
        root: NodeId,
        viewport_width: f32,
        viewport_height: f32,
    ) -> Result<(), Box<dyn Error>> {
        self.tree.compute_layout(root, available_space(viewport_width, viewport_height))?;
        Ok(())
    }

    pub fn compute_with_text_measurer<M: TextMeasurer>(
        &mut self,
        root: NodeId,
        viewport_width: f32,
        viewport_height: f32,
        measurer: &mut M,
    ) -> Result<(), Box<dyn Error>> {
        self.tree.compute_layout_with_measure(
            root,
            available_space(viewport_width, viewport_height),
            |inputs, _, node_context, style| {
                taffy::compute_leaf_layout(
                    inputs,
                    style,
                    |_, _| 0.0,
                    |known_dimensions, available_space| {
                        if let Some(Some(request)) = node_context.as_deref() {
                            measurer.measure(request, known_dimensions, available_space)
                        } else {
                            Size::ZERO
                        }
                    },
                )
            },
        )?;
        Ok(())
    }

    pub fn layout(&self, node: NodeId) -> Result<LayoutBox, Box<dyn Error>> {
        let layout = self.tree.layout(node)?;
        Ok(LayoutBox {
            x: layout.location.x,
            y: layout.location.y,
            width: layout.size.width,
            height: layout.size.height,
        })
    }

    pub fn node_count(&self) -> usize {
        self.tree.total_node_count()
    }
}

fn available_space(width: f32, height: f32) -> Size<AvailableSpace> {
    Size {
        width: AvailableSpace::Definite(width.max(0.0)),
        height: AvailableSpace::Definite(height.max(0.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestMeasurer;

    impl TextMeasurer for TestMeasurer {
        fn measure(
            &mut self,
            request: &TextMeasureRequest,
            _known_dimensions: Size<Option<f32>>,
            _available_space: Size<AvailableSpace>,
        ) -> Size<f32> {
            Size {
                width: request.text.chars().count() as f32 * request.font_size * 0.5,
                height: request.line_height,
            }
        }
    }

    #[test]
    fn computes_a_fixed_size_leaf() {
        let mut engine = LayoutEngine::new();
        let node = engine.create_leaf(TaffyStyle {
            size: LayoutSize {
                width: Dimension::length(120.0),
                height: Dimension::length(48.0),
            },
            ..Default::default()
        }).expect("leaf should be created");

        engine.compute(node, 800.0, 600.0).expect("layout should compute");

        let result = engine.layout(node).expect("layout should exist");
        assert_eq!(result.width, 120.0);
        assert_eq!(result.height, 48.0);
    }

    #[test]
    fn delegates_text_intrinsic_size_to_measurer() {
        let mut engine = LayoutEngine::new();
        let text = engine.create_text_leaf(
            TaffyStyle::default(),
            TextMeasureRequest {
                text: "RustyWeb".to_owned(),
                font_size: 10.0,
                line_height: 16.0,
            },
        ).expect("text node should be created");

        let mut measurer = TestMeasurer;
        engine.compute_with_text_measurer(text, 800.0, 600.0, &mut measurer)
            .expect("text layout should compute");

        let result = engine.layout(text).expect("text layout should exist");
        assert_eq!(result.width, 40.0);
        assert_eq!(result.height, 16.0);
    }
}
