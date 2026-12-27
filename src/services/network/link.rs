/// the kind of connection the machine is on
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Link {
    /// no connection
    #[default]
    Offline,

    /// over a cable
    Wired,

    /// over wifi
    Wifi,

    /// vpn, bluetooth tethering and the rest
    Other,
}

impl Link {
    /// the link for networkmanager's own name for it, like `"802-11-wireless"`
    // networkmanager names the kind after the settings it uses
    pub fn from_type(kind: &str) -> Self {
        match kind {
            "802-3-ethernet" => Self::Wired,
            "802-11-wireless" => Self::Wifi,
            _ => Self::Other,
        }
    }
}
