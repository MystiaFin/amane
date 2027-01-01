mod offsets;
mod targets;

use crate::Size;
use crate::graphics::{Area, Renderer};
use crate::input::Target;

use super::Widget;

/// shows part of a widget that is too wide or too tall for its space, and scrolls it
pub struct ScrollArea {
    // the view builds a fresh area on every redraw, so the offset is kept under this name
    id: &'static str,

    child: Box<dyn Widget>,

    scroll_direction: ScrollDirection,

    width: Size,
    height: Size,
}

/// which way a scroll area scrolls
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollDirection {
    /// up and down, for a `Column`
    #[default]
    Vertical,

    /// left and right, for a `Row`
    Horizontal,
}

impl ScrollArea {
    /// the id is where amane keeps how far it is scrolled, so give each scroll area its own
    pub fn new(id: &'static str, child: impl Widget + 'static) -> Self {
        Self {
            id,
            child: Box::new(child),
            scroll_direction: ScrollDirection::Vertical,
            width: Size::Parent,
            height: Size::Parent,
        }
    }

    /// as wide as its parent lets it unless you set this
    pub fn width(mut self, width: impl Into<Size>) -> Self {
        self.width = width.into();

        self
    }

    /// as tall as its parent lets it unless you set this
    pub fn height(mut self, height: impl Into<Size>) -> Self {
        self.height = height.into();

        self
    }

    /// which way it scrolls; vertical by default
    ///
    /// use `Horizontal` for a `Row` and `Vertical` for a `Column`
    pub fn scroll_direction(mut self, direction: ScrollDirection) -> Self {
        self.scroll_direction = direction;

        self
    }

    // how far the child can move before its bottom or side edge meets the area's
    fn farthest(&self, area: Area) -> f32 {
        let (content, viewport) = match self.scroll_direction {
            ScrollDirection::Vertical => (self.child.height().resolve(area.height), area.height),
            ScrollDirection::Horizontal => (self.child.width().resolve(area.width), area.width),
        };

        f32::max(content - viewport, 0.0)
    }

    // the child at its full size, moved by the offset
    fn child_area(&self, area: Area) -> Area {
        let offset = offsets::get(self.id).clamp(0.0, self.farthest(area));

        let width = self.child.width().resolve(area.width);
        let height = self.child.height().resolve(area.height);

        let (x, y) = match self.scroll_direction {
            ScrollDirection::Vertical => (area.x, area.y - offset),
            ScrollDirection::Horizontal => (area.x - offset, area.y),
        };

        Area::new(x, y, width, height)
    }
}

impl Widget for ScrollArea {
    fn width(&self) -> Size {
        self.width
    }

    fn height(&self) -> Size {
        self.height
    }

    fn draw(&self, renderer: &mut Renderer, area: Area) {
        let mut inside = renderer.group();

        self.child.draw(&mut inside, self.child_area(area));

        renderer.clip(inside, area, 0.0.into());
    }

    fn collect_targets(&self, area: Area, targets: &mut Vec<Target>) {
        targets::collect_targets(self, area, targets);
    }
}
