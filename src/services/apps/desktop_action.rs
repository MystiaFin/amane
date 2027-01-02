use crate::spawn;

/// one of the extra things a program offers in its menu, like "New Private Window"
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopAction {
    pub(crate) name: String,
    pub(crate) exec: String,
}

impl DesktopAction {
    /// what the action is called, like `"New Private Window"`
    pub fn name(&self) -> &str {
        &self.name
    }

    /// the command line that runs it, without the `%f` style placeholders
    pub fn exec(&self) -> &str {
        &self.exec
    }

    /// runs the action and moves on without waiting for it
    pub fn launch(&self) {
        spawn(&self.exec);
    }
}
