use std::fmt;

/// what a pam message is for
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PamMessageKind {
    /// something to tell the user
    Info,

    /// a problem to tell the user about, the attempt may still go on
    Error,

    /// a question to answer with `Pam::respond`
    Prompt {
        /// false when the answer should be hidden while typing, like a password
        visible: bool,
    },
}

/// one message or prompt from pam
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PamMessage {
    pub(super) id: u64,
    pub(super) text: String,
    pub(super) kind: PamMessageKind,
}

impl PamMessage {
    /// its number, which `Pam::respond` takes
    pub fn id(&self) -> u64 {
        self.id
    }

    /// the text to show
    pub fn text(&self) -> &str {
        &self.text
    }

    /// whether it is a prompt, an error or only information
    pub fn kind(&self) -> PamMessageKind {
        self.kind
    }
}

/// how an authentication attempt ended
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PamResult {
    /// the user is who they say they are
    Success,

    /// the password or the account was turned down
    Rejected(PamError),

    /// it was cancelled
    Aborted,

    /// pam itself failed
    Error(PamError),
}

/// why pam couldn't start, take an answer or accept the user
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PamError {
    /// another attempt is still running
    Busy,

    /// the prompt was already answered, or belongs to another attempt
    NoPrompt,

    /// a value pam can't take, with the name of the value
    InvalidInput(&'static str),

    /// `$USER` is not set, or is not valid text
    UserUnavailable,

    /// pam changed which user it was checking
    UserChanged,

    /// the thread running pam failed, with the reason
    Worker(String),

    /// an error from pam itself
    Native {
        /// pam's own number for the error
        code: i32,

        /// pam's own text for the error
        message: String,
    },
}

impl fmt::Display for PamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("authentication is already running"),
            Self::NoPrompt => f.write_str("this prompt is not waiting for a response"),
            Self::InvalidInput(field) => write!(f, "invalid PAM {field}"),
            Self::UserUnavailable => f.write_str("USER is not set or is not valid text"),
            Self::UserChanged => f.write_str("PAM changed the authenticated user"),
            Self::Worker(message) => write!(f, "PAM worker: {message}"),
            Self::Native { code, message } => write!(f, "PAM error {code}: {message}"),
        }
    }
}

impl std::error::Error for PamError {}
