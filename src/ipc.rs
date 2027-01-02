use std::collections::HashMap;
use std::env;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

/// a call to a handler the shell set up with `App::ipc`
pub struct IpcCall {
    pub(crate) name: String,

    pub(crate) arguments: Vec<String>,
}

type Handler = fn(&[String]) -> String;

#[derive(Default)]
pub struct IpcHandlers {
    pub by_name: HashMap<String, Handler>,
}

impl IpcCall {
    /// a call to the handler `name`, with its arguments
    pub fn new(name: &str, arguments: &[String]) -> Self {
        Self {
            name: String::from(name),
            arguments: arguments.to_vec(),
        }
    }

    /// checks that the name and arguments fit the socket's one-value-per-line format
    pub fn validate(&self) -> io::Result<()> {
        /*
         * a newline would split the name or one argument into two on the shell's side,
         * and the shell's line reader drops a carriage return right before a newline
         */
        let has_line_break = self.name.contains(['\n', '\r'])
            || self
                .arguments
                .iter()
                .any(|argument| argument.contains(['\n', '\r']));

        if has_line_break {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "names and arguments can't contain newlines or carriage returns",
            ));
        }

        Ok(())
    }

    /// sends the call: the name goes on the first line, then each argument on its own line
    ///
    /// returns an error without writing anything if the name or an argument contains a newline
    /// or a carriage return
    pub fn write(&self, writer: &mut impl Write) -> io::Result<()> {
        self.validate()?;

        writeln!(writer, "{}", self.name)?;

        for argument in &self.arguments {
            writeln!(writer, "{argument}")?;
        }

        Ok(())
    }

    // reads until the sender closes its side, which marks the end of the call
    pub(crate) fn read(reader: impl Read) -> io::Result<Self> {
        let mut lines = BufReader::new(reader).lines();

        let Some(name) = lines.next() else {
            return Err(io::ErrorKind::UnexpectedEof.into());
        };

        let name = name?;

        let arguments = lines.collect::<io::Result<Vec<String>>>()?;

        Ok(Self { name, arguments })
    }
}

impl IpcHandlers {
    pub fn insert(&mut self, name: &str, handler: Handler) {
        self.by_name.insert(String::from(name), handler);
    }

    // the reply is whatever the handler returns, so an unknown name answers in words too
    pub fn run(&self, call: &IpcCall) -> String {
        let Some(handler) = self.by_name.get(&call.name) else {
            return format!("no handler named {}", call.name);
        };

        handler(&call.arguments)
    }
}

/// the socket file a running shell takes calls on
///
/// panics when `XDG_RUNTIME_DIR` is not set
pub fn ipc_socket() -> PathBuf {
    // every wayland session sets this, and it is private to the logged in user
    let runtime_directory =
        env::var_os("XDG_RUNTIME_DIR").expect("failed to find socket: XDG_RUNTIME_DIR is not set");

    PathBuf::from(runtime_directory).join("amane.sock")
}

/// connects to the socket of the running shell
pub fn ipc_connect() -> io::Result<UnixStream> {
    UnixStream::connect(ipc_socket())
}

/// sends a call over a connected socket and waits for the shell's reply
///
/// an empty reply is `Ok("")`. the shell writes one NUL byte when its handler returns an
/// empty string, so zero bytes back means the shell closed the connection. a handler that
/// returns exactly `"\0"` gets the same reply as an empty string
pub fn ipc_send(mut stream: UnixStream, call: &IpcCall) -> io::Result<String> {
    call.write(&mut stream)?;

    // closing our sending side is how the shell knows the call is complete
    stream.shutdown(Shutdown::Write)?;

    let mut reply = String::new();

    stream.read_to_string(&mut reply)?;

    if reply.is_empty() {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }

    if reply == "\0" {
        return Ok(String::new());
    }

    Ok(reply)
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    #[test]
    fn rejects_newlines_in_names_and_arguments() {
        let bad_name = IpcCall::new("say\nmore", &[]);
        assert_eq!(
            bad_name.validate().expect_err("accepted newline").kind(),
            io::ErrorKind::InvalidInput
        );

        let bad_argument = IpcCall::new("say", &[String::from("line one\nline two")]);
        assert_eq!(
            bad_argument
                .validate()
                .expect_err("accepted newline")
                .kind(),
            io::ErrorKind::InvalidInput
        );

        let mut written = Vec::new();
        assert!(bad_argument.write(&mut written).is_err());
        assert!(written.is_empty());
    }

    #[test]
    fn rejects_carriage_returns_in_names_and_arguments() {
        let bad_name = IpcCall::new("say\r", &[]);
        assert_eq!(
            bad_name
                .validate()
                .expect_err("accepted carriage return")
                .kind(),
            io::ErrorKind::InvalidInput
        );

        let bad_argument = IpcCall::new("say", &[String::from("hello\r")]);
        assert_eq!(
            bad_argument
                .validate()
                .expect_err("accepted carriage return")
                .kind(),
            io::ErrorKind::InvalidInput
        );

        let mut written = Vec::new();
        assert!(bad_argument.write(&mut written).is_err());
        assert!(written.is_empty());
    }

    // a fake shell that reads one call, writes `reply`, then closes the socket
    fn start_shell(reply: &'static [u8]) -> (UnixStream, thread::JoinHandle<()>) {
        let (client, server) = UnixStream::pair().expect("failed to make socket pair");

        let shell = thread::spawn(move || {
            IpcCall::read(&server).expect("failed to read call");
            (&server).write_all(reply).expect("failed to write reply");
        });

        (client, shell)
    }

    #[test]
    fn empty_reply_returns_an_empty_string() {
        let (client, shell) = start_shell(b"\0");
        let call = IpcCall::new("say", &[]);

        let reply = ipc_send(client, &call).expect("rejected an empty reply");

        shell.join().expect("shell side panicked");

        assert!(reply.is_empty());
    }

    #[test]
    fn closed_connection_is_an_error() {
        let (client, shell) = start_shell(b"");
        let call = IpcCall::new("say", &[]);

        let error = ipc_send(client, &call).expect_err("accepted a closed connection");

        shell.join().expect("shell side panicked");

        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn returns_the_reply() {
        let (client, shell) = start_shell(b"showing: hello");
        let call = IpcCall::new("say", &[String::from("hello")]);

        let reply = ipc_send(client, &call).expect("failed to call");

        shell.join().expect("shell side panicked");

        assert_eq!(reply, "showing: hello");
    }

    #[test]
    fn writes_one_value_per_line() {
        let call = IpcCall::new("say", &[String::from("hello"), String::from("world")]);
        let mut written = Vec::new();

        call.write(&mut written).expect("failed to write call");

        let text = String::from_utf8(written).expect("wrote invalid text");
        assert_eq!(text, "say\nhello\nworld\n");
    }
}
