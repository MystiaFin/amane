/// a screen the compositor shows windows on, handed to views made once per monitor
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    /// the connector's name, like `"DP-1"`
    pub name: String,

    /// how wide it is, in widget units, with the compositor's and the app's scale factors
    /// already accounted for
    pub width: u32,

    /// how tall it is, in the same units as the width
    pub height: u32,
}
