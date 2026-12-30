pub mod measure;

use crate::graphics::{Area, Renderer};
use crate::input::Target;
use crate::{Align, Justify, Size};

use super::Widget;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Row,
    Column,
}

pub struct Layout {
    direction: Direction,
    children: Vec<Box<dyn Widget>>,

    // what the children need, used when no size was given
    measured_width: Size,
    measured_height: Size,

    pub width: Option<Size>,
    pub height: Option<Size>,

    pub justify: Justify,
    pub align: Align,

    // the empty space between each pair of children
    gap: f32,
}

impl Layout {
    pub fn new(direction: Direction, children: Vec<Box<dyn Widget>>) -> Self {
        // children never change after this, so their size can be worked out once
        let measured_width = measure::width(direction, &children, 0.0);
        let measured_height = measure::height(direction, &children, 0.0, None);

        Self {
            direction,
            children,
            measured_width,
            measured_height,
            width: None,
            height: None,
            justify: Justify::default(),
            align: Align::default(),
            gap: 0.0,
        }
    }

    // gaps change how much room the children need, so they are measured again
    pub fn set_gap(&mut self, gap: f32) {
        self.gap = gap;

        self.measured_width = measure::width(self.direction, &self.children, gap);
        self.measured_height = measure::height(self.direction, &self.children, gap, None);
    }

    // the area's length along the direction, then its length across it
    fn span(&self, area: Area) -> (f32, f32) {
        match self.direction {
            Direction::Row => (area.width, area.height),
            Direction::Column => (area.height, area.width),
        }
    }

    // the space each Parent-sized child gets: what the fixed children leave, split evenly
    fn share(sizes: impl Iterator<Item = Size>, gap: f32, available: f32) -> f32 {
        let mut used = gap;
        let mut filling = 0;

        for size in sizes {
            match size {
                Size::Fixed(pixels) => used += pixels,
                Size::Parent => filling += 1,
            }
        }

        if filling == 0 {
            return 0.0;
        }

        f32::max(available - used, 0.0) / filling as f32
    }

    // the same across the layout: each Parent-sized child's width
    fn share_width(&self, available: f32) -> f32 {
        let gaps = measure::gaps(&self.children, self.gap);

        Self::share(
            self.children.iter().map(|child| child.width()),
            gaps,
            available,
        )
    }

    // where each child goes, one after another along the direction
    fn place(&self, area: Area) -> Vec<Area> {
        let (available, room) = self.span(area);
        let gaps = measure::gaps(&self.children, self.gap);

        // each child's length along the direction, then its thickness across it
        let sizes = match self.direction {
            Direction::Row => {
                // widths come first, since a child's height may depend on the width it gets
                let share = self.share_width(available);

                self.children
                    .iter()
                    .map(|child| {
                        let length = child.width().resolve(share);
                        let thickness = child.height_for(length).resolve(room);

                        (length, thickness)
                    })
                    .collect::<Vec<_>>()
            }
            Direction::Column => {
                // widths are known here, so ask each child for its height at that width first
                let widths = self
                    .children
                    .iter()
                    .map(|child| child.width().resolve(room))
                    .collect::<Vec<_>>();

                let heights = self
                    .children
                    .iter()
                    .zip(&widths)
                    .map(|(child, width)| child.height_for(*width))
                    .collect::<Vec<_>>();

                let share = Self::share(heights.iter().copied(), gaps, available);

                heights
                    .into_iter()
                    .zip(widths)
                    .map(|(height, width)| (height.resolve(share), width))
                    .collect()
            }
        };

        let used = gaps + sizes.iter().map(|(length, _)| length).sum::<f32>();

        /*
         * Parent-sized children already took the free space, so this is 0 when there are any;
         * negative when the children overflow, which center and end spill past the start
         */
        let free = available - used;
        let (lead, spread) = self.justify.spread(free, self.children.len());

        // justify's spacing comes on top of the fixed gap
        let gap = spread + self.gap;

        let mut current = lead;
        let mut child_areas = Vec::new();

        for (length, thickness) in sizes {
            let offset = self.align.offset(room - thickness);

            let (x, y, width, height) = match self.direction {
                Direction::Row => (area.x + current, area.y + offset, length, thickness),
                Direction::Column => (area.x + offset, area.y + current, thickness, length),
            };

            child_areas.push(Area::new(x, y, width, height));

            current += length + gap;
        }

        child_areas
    }
}

impl Widget for Layout {
    fn width(&self) -> Size {
        self.width.unwrap_or(self.measured_width)
    }

    fn height(&self) -> Size {
        self.height.unwrap_or(self.measured_height)
    }

    fn height_for(&self, width: f32) -> Size {
        if let Some(height) = self.height {
            return height;
        }

        let width = match self.direction {
            Direction::Row => self.share_width(width),
            Direction::Column => width,
        };

        measure::height(self.direction, &self.children, self.gap, Some(width))
    }

    fn draw(&self, renderer: &mut Renderer, area: Area) {
        let child_areas = self.place(area);

        for (child, child_area) in self.children.iter().zip(child_areas) {
            child.draw(renderer, child_area);
        }
    }

    fn collect_targets(&self, area: Area, targets: &mut Vec<Target>) {
        let child_areas = self.place(area);

        for (child, child_area) in self.children.iter().zip(child_areas) {
            child.collect_targets(child_area, targets);
        }
    }

    fn draw_and_collect_targets(
        &self,
        renderer: &mut Renderer,
        area: Area,
        targets: &mut Vec<Target>,
    ) {
        let child_areas = self.place(area);

        for (child, child_area) in self.children.iter().zip(child_areas) {
            child.draw_and_collect_targets(renderer, child_area, targets);
        }
    }

}
