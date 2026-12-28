use std::rc::Rc;

use crate::input::KeyHandler;
use crate::{Full, Key, Widget};

/// a window that is part of the desktop, like a bar, a dock, a popup or a wallpaper
///
/// for an app with a title bar use `Window`
pub struct LayerWindow {
    pub(crate) width: WindowSize,
    pub(crate) height: WindowSize,

    pub(crate) vertical: Vertical,
    pub(crate) horizontal: Horizontal,

    pub(crate) margin: Margin,
    pub(crate) layer: Layer,
    pub(crate) keyboard: Keyboard,
    pub(crate) zone: Zone,
    pub(crate) reserve: Option<f32>,

    pub(crate) namespace: &'static str,

    pub(crate) visible: bool,

    // none means the whole window takes the pointer
    pub(crate) input_region: Option<Vec<InputArea>>,

    pub(crate) root: Option<Box<dyn Widget>>,

    pub(crate) on_key: Option<KeyHandler>,
}

pub struct LayerWindowNeedsWidth;

pub struct LayerWindowNeedsHeight {
    pub(crate) width: WindowSize,
}

/// how wide or tall a layer window is
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WindowSize {
    /// the whole monitor
    Full,

    /// this many pixels
    Fixed(f32),
}

/// where a layer window sits from top to bottom
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vertical {
    /// stuck to the top edge
    Top,

    /// centered, and stuck to neither edge
    #[default]
    Middle,

    /// stuck to the bottom edge
    Bottom,
}

/// where a layer window sits from left to right
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Horizontal {
    /// stuck to the left edge
    Left,

    /// centered, and stuck to neither edge
    #[default]
    Middle,

    /// stuck to the right edge
    Right,
}

/// a gap in pixels between a layer window and the edges it is stuck to
///
/// a negative one pushes the window past the edge
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Margin {
    /// the gap at the top edge
    pub top: i32,

    /// the gap at the right edge
    pub right: i32,

    /// the gap at the bottom edge
    pub bottom: i32,

    /// the gap at the left edge
    pub left: i32,
}

/// how high a layer window sits, compared to other windows
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layer {
    /// under everything, for wallpapers
    Background,

    /// under normal windows, for desktop widgets
    Bottom,

    /// above normal windows, for bars and docks
    Top,

    /// above everything, even fullscreen windows, for popups and launchers
    #[default]
    Overlay,
}

/// when a layer window gets the keys you press
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Keyboard {
    /// never takes keyboard focus
    #[default]
    None,

    /// takes all keyboard input while open
    Exclusive,

    /// takes focus when clicked
    OnDemand,
}

/// whether a layer window keeps space on the screen for itself
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Zone {
    /// keeps other windows out of the edge the window sits on, for bars
    Reserve,

    /// reserves nothing, stays out of what others reserve
    #[default]
    Respect,

    /// reserves nothing, covers what others reserve, for fullscreen overlays
    Ignore,
}

/// a part of the window that takes pointer input, from its top left corner
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputArea {
    /// how far right of the window's left edge it starts
    pub x: i32,

    /// how far below the window's top edge it starts
    pub y: i32,

    /// how wide it is
    pub width: i32,

    /// how tall it is
    pub height: i32,
}

impl LayerWindow {
    /// starts a layer window
    ///
    /// it needs a width, then a height, before anything else
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> LayerWindowNeedsWidth {
        LayerWindowNeedsWidth
    }

    /// sticks the window to the top or bottom edge, or centers it, the default
    pub fn align_vertical(mut self, vertical: Vertical) -> Self {
        self.vertical = vertical;

        self
    }

    /// sticks the window to the left or right edge, or centers it, the default
    pub fn align_horizontal(mut self, horizontal: Horizontal) -> Self {
        self.horizontal = horizontal;

        self
    }

    /// the old name of `align_vertical`
    #[deprecated(since = "0.1.3", note = "use align_vertical instead")]
    pub fn anchor_vertical(self, vertical: Vertical) -> Self {
        self.align_vertical(vertical)
    }

    /// the old name of `align_horizontal`
    #[deprecated(since = "0.1.3", note = "use align_horizontal instead")]
    pub fn anchor_horizontal(self, horizontal: Horizontal) -> Self {
        self.align_horizontal(horizontal)
    }

    /// the gap to the edges the window is stuck to, none by default
    pub fn margin(mut self, margin: Margin) -> Self {
        self.margin = margin;

        self
    }

    /// how high the window sits compared to others, `Layer::Overlay` by default
    pub fn layer(mut self, layer: Layer) -> Self {
        self.layer = layer;

        self
    }

    /// when the window gets keys, `Keyboard::None` by default
    pub fn keyboard(mut self, keyboard: Keyboard) -> Self {
        self.keyboard = keyboard;

        self
    }

    /// whether other windows stay out of this window's space, `Zone::Respect` by default
    pub fn space(mut self, zone: Zone) -> Self {
        self.zone = zone;

        self
    }

    /// the thickness to reserve from the anchored edge, in logical pixels
    ///
    /// overrides the size-derived thickness, so a surface can draw past the band it reserves,
    /// see `Zone::Reserve`
    pub fn reserve(mut self, thickness: f32) -> Self {
        self.reserve = Some(thickness);

        self
    }

    /// the name compositors match rules on, like niri's `layer-rule`, `"amane"` by default
    ///
    /// only read when the window opens
    pub fn namespace(mut self, namespace: &'static str) -> Self {
        self.namespace = namespace;

        self
    }

    /// shows or hides the window
    ///
    /// a hidden window keeps running and shows again once the view says so
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;

        self
    }

    /// only these areas take the pointer, everywhere else clicks go to the windows below
    pub fn input_region(mut self, areas: Vec<InputArea>) -> Self {
        self.input_region = Some(areas);

        self
    }

    /// no area takes the pointer, so every click goes to the windows below
    pub fn click_through(self) -> Self {
        self.input_region(Vec::new())
    }

    /// runs for each key pressed
    ///
    /// keys only arrive while the window has keyboard focus, see `Keyboard`
    pub fn on_key(mut self, handler: impl Fn(Key) + 'static) -> Self {
        self.on_key = Some(Rc::new(handler));

        self
    }

    /// the widget the window shows
    pub fn child(mut self, child: impl Widget + 'static) -> Self {
        self.root = Some(Box::new(child));

        self
    }
}

impl LayerWindowNeedsWidth {
    pub fn width(self, width: impl Into<WindowSize>) -> LayerWindowNeedsHeight {
        LayerWindowNeedsHeight {
            width: width.into(),
        }
    }
}

impl LayerWindowNeedsHeight {
    pub fn height(self, height: impl Into<WindowSize>) -> LayerWindow {
        LayerWindow {
            width: self.width,
            height: height.into(),

            vertical: Vertical::default(),
            horizontal: Horizontal::default(),

            margin: Margin::default(),
            layer: Layer::default(),
            keyboard: Keyboard::default(),
            zone: Zone::default(),
            reserve: None,

            namespace: "amane",

            visible: true,

            input_region: None,

            root: None,

            on_key: None,
        }
    }
}

impl From<f32> for WindowSize {
    fn from(pixels: f32) -> Self {
        Self::Fixed(pixels)
    }
}

impl From<Full> for WindowSize {
    fn from(_: Full) -> Self {
        Self::Full
    }
}
