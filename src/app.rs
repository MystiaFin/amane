#[cfg(target_env = "gnu")]
use crate::allocator;
use crate::graphics::{GpuSession, font};
use crate::ipc::{self, IpcCall, IpcHandlers};
use crate::scale::ScaleFactor;
use crate::wayland::WaylandApp;
use crate::window::NamedWindow;
use crate::{LayerWindow, Monitor, Window};
use std::{env, process};

/// your shell: the windows it opens and the settings they share
#[derive(Default)]
pub struct App {
    font: Option<String>,
    scale_factor: ScaleFactor,

    windows: Vec<fn() -> LayerWindow>,
    normal_windows: Vec<NamedWindow>,
    per_monitor: Vec<fn(&Monitor) -> LayerWindow>,
    lock: Option<fn(&Monitor) -> LayerWindow>,

    handlers: IpcHandlers,
    ipc_disabled: bool,
}

impl App {
    /// an app with no windows yet
    pub fn new() -> Self {
        Self::default()
    }

    /// the font family every text uses unless it picks its own, your system's `sans-serif` by
    /// default
    pub fn font(mut self, family: &str) -> Self {
        self.font = Some(String::from(family));

        self
    }

    /// scales every window and its widgets, in addition to the monitor's scale
    ///
    /// the default is `1.0`
    ///
    /// panics if the factor is not positive and finite
    pub fn scale_factor(mut self, factor: f32) -> Self {
        self.scale_factor = ScaleFactor::new(factor);

        self
    }

    /// each call adds one more window, on the monitor the compositor chooses
    pub fn window(mut self, view: fn() -> LayerWindow) -> Self {
        self.windows.push(view);

        self
    }

    /// a regular desktop window with a title bar, next to layer windows
    ///
    /// `close_window` takes the name
    pub fn normal_window(mut self, name: &'static str, view: fn() -> Window) -> Self {
        self.normal_windows.push((name, view));

        self
    }

    /// one window on every monitor, following monitors as they are plugged in and out
    pub fn window_per_monitor(mut self, view: fn(&Monitor) -> LayerWindow) -> Self {
        self.per_monitor.push(view);

        self
    }

    /// the lock screen, shown on every monitor once `Lock::start` locks the session
    ///
    /// it stays locked until `Lock::unlock` gets a password pam accepts
    pub fn lock(mut self, view: fn(&Monitor) -> LayerWindow) -> Self {
        self.lock = Some(view);

        self
    }

    /// lets `amane ipc call <name> [arguments...]` run the handler while the shell is running
    pub fn ipc(mut self, name: &str, handler: fn(&[String]) -> String) -> Self {
        self.handlers.insert(name, handler);

        self
    }

    /// runs without an IPC socket, allowing a standalone app alongside the shell
    pub fn without_ipc(mut self) -> Self {
        self.ipc_disabled = true;

        self
    }

    /// opens the windows and runs until the shell is stopped, so call it last
    pub fn run(self) {
        let mut args = env::args();

        // the user's shell binary can have any name, so take it from the arguments
        let binary = args.next().unwrap_or_default();
        let arguments: Vec<String> = args.collect();

        // started from a keybind, so pass the call on instead of opening a second shell
        if arguments.starts_with(&["ipc".into(), "call".into()]) {
            let Some(name) = arguments.get(2) else {
                eprintln!("usage: {binary} ipc call <name> [arguments...]");

                process::exit(1);
            };

            let call = IpcCall::new(name, &arguments[3..]);

            if let Err(error) = call.validate() {
                eprintln!("failed to call: {error}");

                process::exit(1);
            }

            let Ok(stream) = ipc::ipc_connect() else {
                eprintln!("failed to call: {binary} is not running");

                process::exit(1);
            };

            let Ok(reply) = ipc::ipc_send(stream, &call) else {
                eprintln!("failed to call: the shell closed the connection");

                process::exit(1);
            };

            let reply = reply.trim_end();

            if !reply.is_empty() {
                println!("{reply}");
            }

            return;
        }
        let no_windows = self.windows.is_empty() && self.normal_windows.is_empty();

        if no_windows && self.per_monitor.is_empty() && self.lock.is_none() {
            panic!("failed to run: no window set");
        }

        #[cfg(target_env = "gnu")]
        allocator::limit();

        if let Some(family) = &self.font {
            font::set_default(family);
        }

        // Created first and dropped last, including when backend startup unwinds.
        let _gpu = GpuSession;

        let mut backend = WaylandApp::new(
            self.windows,
            self.normal_windows,
            self.per_monitor,
            self.lock,
            if self.ipc_disabled {
                None
            } else {
                Some(self.handlers)
            },
            self.scale_factor,
        );

        backend.run();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_scale_factors_before_connecting() {
        for factor in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(std::panic::catch_unwind(|| App::new().scale_factor(factor)).is_err());
        }
    }
}
