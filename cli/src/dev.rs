use std::path::Path;
use std::process::{Child, Command, ExitCode};

use crate::cargo;
use crate::{paths, project, watch};

pub fn run() -> ExitCode {
    let config = paths::config();

    let mut shell = None;

    loop {
        // taken before building, so a save during the build still starts another one
        let before = watch::snapshot(&config);
        let mut seen = before;

        if let Some(project) = project::prepare() {
            // prepare rewrites Cargo.toml and may touch main.rs, which is not a save by the user
            seen = watch::snapshot(&config);

            // a failed build keeps the old shell on screen while the error is fixed
            if cargo::build(&project) {
                stop(shell.take());

                shell = start(&project);

                // sync rewrites Cargo.lock too, which is not a save by the user
                if project::sync_lock(&config, &project) {
                    seen.lock = watch::snapshot(&config).lock;
                }
            }
        }

        watch::wait_for_change(&config, &seen);

        println!("change found, rebuilding");
    }
}

fn start(project: &Path) -> Option<Child> {
    let binary = cargo::binary(project);

    let Ok(child) = Command::new(&binary).spawn() else {
        eprintln!("failed to start {}", binary.display());

        return None;
    };

    Some(child)
}

fn stop(shell: Option<Child>) {
    let Some(mut shell) = shell else {
        return;
    };

    let _ = shell.kill();

    // waiting collects the exit status so the old shell does not linger as a zombie
    let _ = shell.wait();
}
