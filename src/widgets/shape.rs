mod arc;
mod circle;
mod line;
mod path;
mod round;

use crate::graphics::{self, Cap, Color};

pub use arc::Arc;
pub use circle::Circle;
pub use line::Line;
pub use path::Path;

pub struct Style {
    pub(crate) fill: Color,

    pub(crate) stroke_thickness: f32,
    pub(crate) stroke_color: Color,
    pub(crate) cap: Cap,

    pub(crate) opacity: f32,
}

/// something a canvas draws, every shape gets the same builder methods for how it looks
pub trait Shape {
    /// the outline in the canvas's own coordinates, for a canvas of this size
    fn trace(&self, width: f32, height: f32) -> Option<graphics::BezierPath>;

    /// the fill, stroke and opacity it is drawn with
    fn style(&self) -> &Style;

    /// the same as `style`, to change it
    fn style_mut(&mut self) -> &mut Style;

    /// paints the inside, nothing by default
    fn fill(mut self, color: impl Into<Color>) -> Self
    where
        Self: Sized,
    {
        self.style_mut().fill = color.into();

        self
    }

    /// draws the outline, this many pixels thick, nothing by default
    fn stroke(mut self, thickness: f32, color: impl Into<Color>) -> Self
    where
        Self: Sized,
    {
        self.style_mut().stroke_thickness = thickness;
        self.style_mut().stroke_color = color.into();

        self
    }

    /// how the ends of an open line look, `Cap::Butt` by default
    fn cap(mut self, cap: Cap) -> Self
    where
        Self: Sized,
    {
        self.style_mut().cap = cap;

        self
    }

    /// how visible the shape is, 0 is invisible and 1 fully shown
    fn opacity(mut self, opacity: f32) -> Self
    where
        Self: Sized,
    {
        self.style_mut().opacity = opacity;

        self
    }
}

// a new shape draws nothing until it gets a fill or a stroke
impl Default for Style {
    fn default() -> Self {
        Self {
            fill: Color::TRANSPARENT,

            stroke_thickness: 0.0,
            stroke_color: Color::TRANSPARENT,
            cap: Cap::Butt,

            opacity: 1.0,
        }
    }
}
