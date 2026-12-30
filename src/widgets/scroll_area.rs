mod offsets;
mod targets;

use crate::Size;
use crate::graphics::{Area, Renderer};
use crate::input::Target;

use super::Widget;

/// shows part of a widget that is too tall for its space, and scrolls it up and down
pub struct ScrollArea {
    // the view builds a fresh area on every redraw, so the offset is kept under this name
    id: &'static str,

    child: Box<dyn Widget>,

    width: Size,
    height: Size,
}

impl ScrollArea {
    /// the id is where amane keeps how far it is scrolled, so give each scroll area its own
    pub fn new(id: &'static str, child: impl Widget + 'static) -> Self {
        Self {
            id,
            child: Box::new(child),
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

    // the child's width and full height in the area, width first since wrapped text needs it
    fn content(&self, area: Area) -> (f32, f32) {
        let width = self.child.width().resolve(area.width);
        let height = self.child.height_for(width).resolve(area.height);

        (width, height)
    }

    // how far the child can move up before its bottom edge meets the area's
    fn farthest(&self, area: Area) -> f32 {
        let (_, height) = self.content(area);

        f32::max(height - area.height, 0.0)
    }

    // the child at its full size, moved up by the offset
    fn child_area(&self, area: Area) -> Area {
        let (width, height) = self.content(area);
        let farthest = f32::max(height - area.height, 0.0);
        let offset = offsets::get(self.id).clamp(0.0, farthest);

        Area::new(area.x, area.y - offset, width, height)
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
