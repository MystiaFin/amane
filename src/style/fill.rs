use crate::{Color, Gradient, Image};

/// what a rectangle is painted with
pub enum Fill {
    /// one color, a hex string like `"#1e1e2e"` works too
    Color(Color),

    /// colors that blend into each other
    Gradient(Gradient),

    /// a picture
    Image(Image),

    /// paints nothing and cuts its shape out of the rectangle holding it
    Mask,
}

/// a fill that paints nothing and cuts its shape out of the rectangle holding it, like
/// `.fill(Mask)`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mask;

impl From<Color> for Fill {
    fn from(color: Color) -> Self {
        Self::Color(color)
    }
}

// a string is a hex color like "#1e1e2e"
impl From<&str> for Fill {
    fn from(hex: &str) -> Self {
        Self::Color(Color::from(hex))
    }
}

impl From<Gradient> for Fill {
    fn from(gradient: Gradient) -> Self {
        Self::Gradient(gradient)
    }
}

impl From<super::Image> for Fill {
    fn from(image: Image) -> Self {
        Self::Image(image)
    }
}

impl From<Mask> for Fill {
    fn from(_: Mask) -> Self {
        Self::Mask
    }
}
