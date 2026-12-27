pub mod focus;
mod pointer;
mod target;

pub use pointer::Pointer;
pub use target::{Handlers, KeyHandler, Target, clip};

/// a mouse button
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Button {
    /// the main button
    #[default]
    Left,

    /// the button that usually opens a menu
    Right,

    /// pressing down on the scroll wheel
    Middle,
}

/// a key on the keyboard
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// a key that types something: a letter, digit or symbol, already shifted
    Character(char),

    /// the enter key
    Enter,

    /// the escape key
    Escape,

    /// the tab key
    Tab,

    /// the backspace key
    Backspace,

    /// the space bar
    Space,

    /// the up arrow
    Up,

    /// the down arrow
    Down,

    /// the left arrow
    Left,

    /// the right arrow
    Right,

    /// the home key
    Home,

    /// the end key
    End,

    /// a key amane has no name for yet
    Other,
}

/// where the pointer is, measured from a widget's top-left corner
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    /// how far right of the left edge
    pub x: f32,

    /// how far below the top edge
    pub y: f32,
}

// how many pixels a compositor usually reports for one wheel step
pub const PIXELS_PER_LINE: f32 = 15.0;

/// how far the user scrolled, measured in lines, so a mouse wheel and a touchpad move things
/// the same distance
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Scroll {
    /// positive scrolls right
    pub x: f32,

    /// positive scrolls down
    pub y: f32,
}

/// the pointer's look while it is over a widget
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    /// the normal arrow
    Default,

    /// a pointing hand, for things you can click
    Pointer,

    /// the bar shown over text you can type in or select
    Text,

    /// an open hand, for things you can drag
    Grab,

    /// a closed hand, while dragging
    Grabbing,

    /// for moving something around
    Move,

    /// for something that can't be used right now
    NotAllowed,

    /// for when the user has to wait
    Wait,

    /// a thin cross, for picking an exact spot
    Crosshair,

    /// for dragging the top edge
    ResizeTop,

    /// for dragging the bottom edge
    ResizeBottom,

    /// for dragging the left edge
    ResizeLeft,

    /// for dragging the right edge
    ResizeRight,

    /// for dragging the top left corner
    ResizeTopLeft,

    /// for dragging the top right corner
    ResizeTopRight,

    /// for dragging the bottom left corner
    ResizeBottomLeft,

    /// for dragging the bottom right corner
    ResizeBottomRight,

    /// for changing the width
    ResizeHorizontal,

    /// for changing the height
    ResizeVertical,
}

pub mod cursor_names {
    #![allow(non_upper_case_globals)]

    use super::Cursor;

    /// short for `Cursor::Default`
    /*
     * values, not types, so `Text` and `Pointer` can sit next to
     * the Text widget without a Cursor:: prefix
     */
    pub const Default: Cursor = Cursor::Default;

    /// short for `Cursor::Pointer`
    pub const Pointer: Cursor = Cursor::Pointer;

    /// short for `Cursor::Text`
    pub const Text: Cursor = Cursor::Text;

    /// short for `Cursor::Grab`
    pub const Grab: Cursor = Cursor::Grab;

    /// short for `Cursor::Grabbing`
    pub const Grabbing: Cursor = Cursor::Grabbing;

    /// short for `Cursor::Move`
    pub const Move: Cursor = Cursor::Move;

    /// short for `Cursor::NotAllowed`
    pub const NotAllowed: Cursor = Cursor::NotAllowed;

    /// short for `Cursor::Wait`
    pub const Wait: Cursor = Cursor::Wait;

    /// short for `Cursor::Crosshair`
    pub const Crosshair: Cursor = Cursor::Crosshair;

    /// short for `Cursor::ResizeTop`
    pub const ResizeTop: Cursor = Cursor::ResizeTop;

    /// short for `Cursor::ResizeBottom`
    pub const ResizeBottom: Cursor = Cursor::ResizeBottom;

    /// short for `Cursor::ResizeLeft`
    pub const ResizeLeft: Cursor = Cursor::ResizeLeft;

    /// short for `Cursor::ResizeRight`
    pub const ResizeRight: Cursor = Cursor::ResizeRight;

    /// short for `Cursor::ResizeTopLeft`
    pub const ResizeTopLeft: Cursor = Cursor::ResizeTopLeft;

    /// short for `Cursor::ResizeTopRight`
    pub const ResizeTopRight: Cursor = Cursor::ResizeTopRight;

    /// short for `Cursor::ResizeBottomLeft`
    pub const ResizeBottomLeft: Cursor = Cursor::ResizeBottomLeft;

    /// short for `Cursor::ResizeBottomRight`
    pub const ResizeBottomRight: Cursor = Cursor::ResizeBottomRight;

    /// short for `Cursor::ResizeHorizontal`
    pub const ResizeHorizontal: Cursor = Cursor::ResizeHorizontal;

    /// short for `Cursor::ResizeVertical`
    pub const ResizeVertical: Cursor = Cursor::ResizeVertical;
}
