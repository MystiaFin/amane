mod canvas;
mod column;
mod layout;
mod rectangle;
mod row;
mod scroll_area;
mod shape;
mod stack;
mod text;
mod text_input;

use crate::Size;
use crate::graphics::{Area, Renderer};
use crate::input::Target;

pub use canvas::Canvas;
pub use column::Column;
pub use layout::{Direction, Layout};
pub use rectangle::Rectangle;
pub use row::Row;
pub use scroll_area::ScrollArea;
pub use shape::{Arc, Circle, Line, Path, Shape};
pub use stack::Stack;
pub use text::Text;
pub use text_input::TextInput;

/// something a window can show
///
/// everything you pass to `child` or `children!` is one
pub trait Widget {
    /// how wide it wants to be
    fn width(&self) -> Size;

    /// how tall it wants to be
    fn height(&self) -> Size;

    /// how tall it wants to be when it is given this width
    ///
    /// the same as `height` by default; wrapped text uses the width to work out its height
    fn height_for(&self, _: f32) -> Size {
        self.height()
    }

    /// paints it into the area its parent gave it
    fn draw(&self, renderer: &mut Renderer, area: Area);

    /// draws it and adds its input areas in one go
    ///
    /// the default calls `draw`, then `collect_targets`
    fn draw_and_collect_targets(
        &self,
        renderer: &mut Renderer,
        area: Area,
        targets: &mut Vec<Target>,
    ) {
        self.draw(renderer, area);

        self.collect_targets(area, targets);

    }

    /// widgets that react to the pointer add their area, containers pass theirs on to children
    fn collect_targets(&self, _: Area, _: &mut Vec<Target>) {}
}
