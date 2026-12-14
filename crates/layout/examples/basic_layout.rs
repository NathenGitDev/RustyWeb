use rustyweb_layout::{Dimension, Display, FlexDirection, LayoutEngine, LayoutSize, TaffyStyle};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut layout = LayoutEngine::new();

    let first = layout.create_leaf(TaffyStyle {
        size: LayoutSize {
            width: Dimension::from_length(160.0),
            height: Dimension::from_length(80.0),
        },
        ..Default::default()
    })?;

    let second = layout.create_leaf(TaffyStyle {
        size: LayoutSize {
            width: Dimension::from_length(220.0),
            height: Dimension::from_length(80.0),
        },
        ..Default::default()
    })?;

    let root = layout.create_container(
        TaffyStyle {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            size: LayoutSize {
                width: Dimension::from_length(640.0),
                height: Dimension::from_length(360.0),
            },
            ..Default::default()
        },
        &[first, second],
    )?;

    layout.compute(root, 1280.0, 800.0)?;

    println!("Root: {:?}", layout.layout(root)?);
    println!("First child: {:?}", layout.layout(first)?);
    println!("Second child: {:?}", layout.layout(second)?);

    Ok(())
}
