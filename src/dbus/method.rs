use zbus::blocking::{Connection, MessageIterator};
use zbus::message::Type;
use zbus::{MatchRule, Message};

use super::{Argument, Bus, Value, convert};

/// a call another program made to amane, waiting for its answer
pub struct Method {
    pub(crate) connection: &'static Connection,

    pub(crate) message: Message,

    pub(crate) name: String,

    pub(crate) sender: String,

    pub(crate) arguments: Vec<Value>,
}

// empty when the bus could not be reached
pub struct Methods {
    connection: Option<&'static Connection>,

    messages: Option<MessageIterator>,
}

impl Method {
    /// the name of the method that was called
    pub fn name(&self) -> &str {
        &self.name
    }

    /// the caller's unique name, like `":1.42"`, which a call always carries
    pub fn sender(&self) -> &str {
        &self.sender
    }

    /// what the caller passed along
    pub fn arguments(&self) -> &[Value] {
        &self.arguments
    }

    /// answers the caller
    ///
    /// a failed reply means the caller already left, so there is nobody to tell
    pub fn reply(&self, arguments: &[Argument]) {
        let header = self.message.header();

        if arguments.is_empty() {
            let _ = self.connection.reply(&header, &());

            return;
        }

        let body = convert::body(arguments);

        let _ = self.connection.reply(&header, &body);
    }
}

impl Bus {
    /// waits for each call to this path and interface, so call it from a service thread, and
    /// before `own()`, so the first calls are not missed
    pub fn methods(&self, path: &str, interface: &str) -> Methods {
        let rule = MatchRule::builder()
            .msg_type(Type::MethodCall)
            .path(path)
            .expect("failed to watch method calls: bad path")
            .interface(interface)
            .expect("failed to watch method calls: bad interface name")
            .build();

        let messages = self
            .connection
            .and_then(|connection| MessageIterator::for_match_rule(rule, connection, None).ok());

        Methods {
            connection: self.connection,
            messages,
        }
    }
}

impl Iterator for Methods {
    type Item = Method;

    fn next(&mut self) -> Option<Method> {
        loop {
            // nothing to wait on without a bus
            let (Some(connection), Some(messages)) = (self.connection, self.messages.as_mut())
            else {
                return None;
            };

            // a message that fails to read is skipped, the next one may be fine
            let Ok(message) = messages.next()? else {
                continue;
            };

            let header = message.header();

            let name = header.member().map(|name| name.to_string());
            let sender = header.sender().map(|sender| sender.to_string());

            let method = Method {
                connection,

                name: name.unwrap_or_default(),
                sender: sender.unwrap_or_default(),
                arguments: convert::arguments(&message),

                message,
            };

            return Some(method);
        }
    }
}
