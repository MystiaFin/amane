mod cached;
mod lines;

use swash::FontRef;

use crate::graphics::{Area, Renderer, font};
use crate::{Align, Color, Size, Weight};

use super::Widget;

use lines::Rules;

/// one or more lines of text
pub struct Text {
    content: String,
    size: f32,
    color: Color,
    font: Option<String>,
    weight: Weight,
    rules: Rules,
    align: Align,

    // sized by the letters' own shapes instead of their advance, so an icon centers exactly
    tight: bool,
}

impl Text {
    /// takes anything that turns into a `String`, so `format!` works too
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            size: 16.0,
            color: Color::BLACK,
            font: None,
            weight: Weight::Regular,
            rules: Rules::default(),
            align: Align::Start,
            tight: false,
        }
    }

    /// how big the letters are, 16 by default
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;

        self
    }

    /// the color of the letters, black by default
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;

        self
    }

    /// the font family for this text only, `App::font` sets it for all
    pub fn font(mut self, family: &str) -> Self {
        self.font = Some(String::from(family));

        self
    }

    /// how thick the letters are, `Weight::Regular` by default
    pub fn weight(mut self, weight: impl Into<Weight>) -> Self {
        self.weight = weight.into();

        self
    }

    /// breaks long text into more lines
    ///
    /// its width becomes `Parent`, so give it a parent with a set width
    pub fn wrap(mut self) -> Self {
        self.rules.wrap = true;

        self
    }

    /// cuts off text that doesn't fit and ends it with `"…"`
    ///
    /// its width becomes `Parent`, so give it a parent with a set width
    pub fn elide(mut self) -> Self {
        self.rules.elide = true;

        self
    }

    /// the most lines `wrap` may use
    pub fn max_lines(mut self, count: usize) -> Self {
        self.rules.max_lines = Some(count);

        self
    }

    /// where each line sits inside the text's width, `Start` by default
    ///
    /// with `wrap`, the shorter lines move to the middle or the end
    pub fn align(mut self, align: impl Into<Align>) -> Self {
        self.align = align.into();

        self
    }

    /// measures the letters' own shapes, without the empty room around them, so icons from an
    /// icon font sit in the center
    pub fn tight(mut self) -> Self {
        self.tight = true;

        self
    }

    /// how tall it is once laid out in this width, for wrapped text whose height depends on it
    pub fn height_in(&self, width: f32) -> f32 {
        let font = self.face();

        let arranged = cached::split_into_lines(&self.content, font, self.size, width, self.rules);

        lines::stack_height(font, self.size, arranged.len())
    }

    fn face(&self) -> FontRef<'static> {
        font::load_weighted(self.font.as_deref(), self.weight)
    }
}

impl Widget for Text {
    fn width(&self) -> Size {
        // wrapped or elided text takes the width it is given and fits itself into it
        if self.rules.wrap || self.rules.elide {
            return Size::Parent;
        }

        if self.tight {
            let (left, right) = cached::find_ink(&self.content, self.face(), self.size);

            return Size::Fixed(right - left);
        }

        Size::Fixed(cached::measure(&self.content, self.face(), self.size))
    }

    fn height(&self) -> Size {
        /*
         * no width is known here, so wrapped text without a line limit
         * cannot know its height; layout asks `height_for` instead
         */
        let count = match (self.rules.wrap, self.rules.max_lines) {
            (false, _) => 1,
            (true, Some(count)) => count,
            (true, None) => return Size::Parent,
        };

        Size::Fixed(lines::stack_height(self.face(), self.size, count))
    }

    fn height_for(&self, width: f32) -> Size {
        // wrapped text without a line limit gets its height from the width it is given
        if self.rules.wrap && self.rules.max_lines.is_none() {
            return Size::Fixed(self.height_in(width));
        }

        self.height()
    }

    fn draw(&self, renderer: &mut Renderer, area: Area) {
        let font = self.face();

        // the ink starts at the area's left edge, not the pen
        let area = if self.tight {
            let (left, _) = cached::find_ink(&self.content, font, self.size);

            Area::new(area.x - left, area.y, area.width, area.height)
        } else {
            area
        };

        let arranged =
            cached::split_into_lines(&self.content, font, self.size, area.width, self.rules);

        let line_height = lines::height(font, self.size);
        let spacing = lines::spacing(font, self.size);

        let mut top = area.y;

        for line in arranged {
            let x = match self.align {
                Align::Start => area.x,
                align => {
                    area.x + align.offset(area.width - cached::measure(&line, font, self.size))
                }
            };

            let line_area = Area::new(x, top, area.width, line_height);

            renderer.text(&line, font, self.size, self.color, line_area);

            top += spacing;
        }
    }
}
