use std::process::ExitCode;

use amane::{IpcCall, connect, send};

pub fn run(name: &str, arguments: &[String]) -> ExitCode {
    let call = IpcCall::new(name, arguments);

    // checked first so a newline or carriage return fails before connecting
    if let Err(error) = call.validate() {
        eprintln!("failed to call: {error}");

        return ExitCode::FAILURE;
    }

    let Ok(stream) = connect() else {
        eprintln!("failed to call: amane is not running");

        return ExitCode::FAILURE;
    };

    let Ok(reply) = send(stream, &call) else {
        eprintln!("failed to call: the shell closed the connection");

        return ExitCode::FAILURE;
    };

    println!("{}", reply.trim_end());

    ExitCode::SUCCESS
}
