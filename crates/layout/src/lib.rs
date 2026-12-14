use std::error::Error;

use taffy::prelude::{AvailableSpace, Size, Style, TaffyTree};
use taffy::tree::NodeId;

pub use taffy::prelude::{
    AlignContent, AlignItems, AlignSelf, Dimension, Display, FlexDirection, FlexWrap,
    JustifyContent, LengthPercentage, LengthPercentageAuto, Position, Size as LayoutSize,
    Style as TaffyStyle,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub struct LayoutEngine {
    tree: TaffyTree<()>,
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
        Ok(self.tree.new_leaf(style)?)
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
        let available_space = Size {
            width: AvailableSpace::Definite(viewport_width.max(0.0)),
            height: AvailableSpace::Definite(viewport_height.max(0.0)),
        };

        self.tree.compute_layout(root, available_space)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_a_fixed_size_leaf() {
        let mut engine = LayoutEngine::new();
        let node = engine.create_leaf(TaffyStyle {
            size: LayoutSize {
                width: Dimension::from_length(120.0),
                height: Dimension::from_length(48.0),
            },
            ..Default::default()
        }).expect("leaf should be created");

        engine.compute(node, 800.0, 600.0).expect("layout should compute");

        let result = engine.layout(node).expect("layout should exist");
        assert_eq!(result.width, 120.0);
        assert_eq!(result.height, 48.0);
    }
}
