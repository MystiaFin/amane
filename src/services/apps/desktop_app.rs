use std::path::{Path, PathBuf};

use super::DesktopAction;
use crate::spawn;

/// one installed program, read from its `.desktop` file
#[derive(Debug, Clone, PartialEq)]
pub struct DesktopApp {
    pub(crate) name: String,
    pub(crate) exec: String,
    pub(crate) icon: Option<String>,
    pub(crate) icon_path: Option<PathBuf>,
    pub(crate) description: Option<String>,
    pub(crate) actions: Vec<DesktopAction>,
}

impl DesktopApp {
    /// the program's name, like `"Firefox"`
    pub fn name(&self) -> &str {
        &self.name
    }

    /// the command line that starts it, without the `%f` style placeholders
    pub fn exec(&self) -> &str {
        &self.exec
    }

    /// the icon's name in the icon theme, like `"firefox"`
    pub fn icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    /// the image file for the icon, a png when the theme has one
    pub fn icon_path(&self) -> Option<&Path> {
        self.icon_path.as_deref()
    }

    /// a short line about the program: the entry's `Comment`, or its `GenericName` when it
    /// has none, like `"Web Browser"`
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// the extra things it offers besides starting, in the order the program lists them
    pub fn actions(&self) -> &[DesktopAction] {
        &self.actions
    }

    /// starts the program and moves on without waiting for it
    pub fn launch(&self) {
        spawn(&self.exec);
    }
}
