/// one workspace of the compositor
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub(crate) id: i64,

    // position on its monitor, starting at 1
    pub(crate) index: u32,

    pub(crate) name: Option<String>,
    pub(crate) output: Option<String>,

    // shown on its monitor, even when another monitor has focus
    pub(crate) active: bool,

    pub(crate) focused: bool,
    pub(crate) urgent: bool,

    // how many windows are on it
    pub(crate) windows: u32,
}

impl Workspace {
    /// its number for the compositor, pass this to `Workspaces::focus`
    pub fn id(&self) -> i64 {
        self.id
    }

    /// its position on its monitor, starting at 1
    pub fn index(&self) -> u32 {
        self.index
    }

    /// its name, none when it has none
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// the monitor it is on, like `"DP-1"`, none when it is on no monitor
    pub fn output(&self) -> Option<&str> {
        self.output.as_deref()
    }

    /// true when it is shown on its monitor, even when another monitor has focus
    pub fn active(&self) -> bool {
        self.active
    }

    /// true for the one workspace that has focus
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// true when a window on it asks for attention
    pub fn urgent(&self) -> bool {
        self.urgent
    }

    /// how many windows are on it, 0 when it only shows the desktop
    pub fn windows(&self) -> u32 {
        self.windows
    }
}
