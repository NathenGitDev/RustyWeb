#[derive(Clone, Debug, PartialEq)]
pub struct InlineItem {
    pub text: String,
    pub advance_width: f32,
    pub ascent: f32,
    pub descent: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InlineFragment {
    pub item_index: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineBox {
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub fragments: Vec<InlineFragment>,
}

pub struct InlineFormatter;

impl InlineFormatter {
    pub fn layout(items: &[InlineItem], available_width: f32) -> Vec<LineBox> {
        if items.is_empty() {
            return Vec::new();
        }

        let available_width = available_width.max(0.0);
        let mut lines = Vec::new();
        let mut current = Vec::new();
        let mut current_width = 0.0_f32;
        let mut current_ascent = 0.0_f32;
        let mut current_descent = 0.0_f32;
        let mut y = 0.0_f32;

        for (item_index, item) in items.iter().enumerate() {
            let width = item.advance_width.max(0.0);
            let ascent = item.ascent.max(0.0);
            let descent = item.descent.max(0.0);

            if !current.is_empty() && current_width + width > available_width {
                let height = current_ascent + current_descent;
                lines.push(LineBox {
                    y,
                    width: current_width,
                    height,
                    fragments: std::mem::take(&mut current),
                });
                y += height;
                current_width = 0.0;
                current_ascent = 0.0;
                current_descent = 0.0;
            }

            current.push(InlineFragment {
                item_index,
                x: current_width,
                y,
                width,
                height: ascent + descent,
            });
            current_width += width;
            current_ascent = current_ascent.max(ascent);
            current_descent = current_descent.max(descent);
        }

        if !current.is_empty() {
            lines.push(LineBox {
                y,
                width: current_width,
                height: current_ascent + current_descent,
                fragments: current,
            });
        }

        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_items_into_multiple_lines() {
        let items = vec![
            InlineItem { text: "one".into(), advance_width: 30.0, ascent: 10.0, descent: 3.0 },
            InlineItem { text: "two".into(), advance_width: 30.0, ascent: 10.0, descent: 3.0 },
            InlineItem { text: "three".into(), advance_width: 50.0, ascent: 10.0, descent: 3.0 },
        ];

        let lines = InlineFormatter::layout(&items, 65.0);

        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].width, 60.0);
        assert_eq!(lines[1].width, 50.0);
        assert_eq!(lines[1].y, 13.0);
    }
}
