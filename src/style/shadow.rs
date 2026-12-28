use crate::Color;
use crate::graphics::Area;

/// a shadow for `Rectangle::shadow`
///
/// sharp and right under the rectangle until you blur or offset it
pub struct Shadow {
    pub(crate) color: Color,
    pub(crate) opacity: f32,
    pub(crate) blur: f32,

    pub(crate) x: f32,
    pub(crate) y: f32,

    pub(crate) kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    // cast behind the rectangle, onto whatever is under it
    #[default]
    Drop,

    // along the inside edge, as if the rectangle were pressed in
    Inner,
}

impl Shadow {
    /// cast behind the rectangle
    pub fn drop(color: impl Into<Color>) -> Self {
        Self::new(color.into(), Kind::Drop)
    }

    /// along the inside edge, as if the rectangle were pressed in
    pub fn inner(color: impl Into<Color>) -> Self {
        Self::new(color.into(), Kind::Inner)
    }

    /// how strong it is, 0 is invisible and 1 is the color as given, the default
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;

        self
    }

    /// how soft its edge is, in pixels, 0 by default
    pub fn blur(mut self, amount: f32) -> Self {
        self.blur = amount;

        self
    }

    /// how far it moves right and down, in pixels
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.x = x;
        self.y = y;

        self
    }

    fn new(color: Color, kind: Kind) -> Self {
        Self {
            color,
            opacity: 1.0,
            blur: 0.0,
            x: 0.0,
            y: 0.0,
            kind,
        }
    }

    // opacity thins out whatever alpha the color already has
    pub(crate) fn tint(&self) -> Color {
        let opacity = f32::clamp(self.opacity, 0.0, 1.0);

        let alpha = f32::from(self.color.a) * opacity;

        Color::rgba(
            self.color.r,
            self.color.g,
            self.color.b,
            alpha.round() as u8,
        )
    }

    pub(crate) fn place(&self, area: Area) -> Area {
        Area::new(area.x + self.x, area.y + self.y, area.width, area.height)
    }
}
