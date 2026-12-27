use std::collections::BTreeMap;

/// an answer from d-bus
///
/// the getters give an empty answer for the wrong kind, so a service that is not running just
/// shows nothing
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    /// what a failed call or a missing key gives back
    #[default]
    Nothing,

    /// true or false
    Bool(bool),

    /// every d-bus number kind, so callers never pick between i32, u32 and the rest
    Number(f64),

    /// strings, and object paths like /org/freedesktop/UPower
    Text(String),

    /// arrays, and the fields of a struct
    List(Vec<Value>),

    /// named values, read one with `get`
    Map(BTreeMap<String, Value>),
}

static NOTHING: Value = Value::Nothing;

/// a value sent over d-bus, which checks each argument's exact kind, so these keep it, unlike
/// `Value`
///
/// the `arguments!` macro makes them from plain values
#[derive(Debug, Clone, PartialEq)]
pub enum Argument {
    /// true or false
    Bool(bool),

    /// a whole number, d-bus type `i`
    Int(i32),

    /// a whole number that is never negative, d-bus type `u`
    Unsigned(u32),

    /// a 64-bit whole number, d-bus type `x`
    Long(i64),

    /// a number with a fraction, d-bus type `d`
    Float(f64),

    /// a string
    Text(String),

    /// an object path like /org/freedesktop/NetworkManager, which d-bus treats apart from text
    Path(String),

    /// a list of strings, like the capabilities a notification server answers with
    TextList(Vec<String>),

    /// raw bytes, like a wifi network's name
    Bytes(Vec<u8>),

    /// named values of any kind, like the options of a wifi scan
    Map(BTreeMap<String, Argument>),

    /// named groups of named values, like a networkmanager connection's settings
    Groups(BTreeMap<String, BTreeMap<String, Argument>>),

    /// a value that carries its own kind, like the new value of a property
    Variant(Box<Argument>),
}

/*
 * each getter gives an empty answer for the wrong kind,
 * so a service that is not running just shows nothing
 */
impl Value {
    /// the value of a `Bool`, false for any other kind
    pub fn bool(&self) -> bool {
        let Value::Bool(value) = self else {
            return false;
        };

        *value
    }

    /// the value of a `Number`, 0 for any other kind
    pub fn number(&self) -> f64 {
        let Value::Number(number) = self else {
            return 0.0;
        };

        *number
    }

    /// the value of a `Text`, empty for any other kind
    pub fn text(&self) -> &str {
        let Value::Text(text) = self else {
            return "";
        };

        text
    }

    /// the values of a `List`, empty for any other kind
    pub fn list(&self) -> &[Value] {
        let Value::List(list) = self else {
            return &[];
        };

        list
    }

    /// the value stored under `key` in a `Map`, `Nothing` when it is missing or this isn't a
    /// map
    pub fn get(&self, key: &str) -> &Value {
        let Value::Map(map) = self else {
            return &NOTHING;
        };

        map.get(key).unwrap_or(&NOTHING)
    }
}

impl From<bool> for Argument {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i32> for Argument {
    fn from(value: i32) -> Self {
        Self::Int(value)
    }
}

impl From<u32> for Argument {
    fn from(value: u32) -> Self {
        Self::Unsigned(value)
    }
}

impl From<i64> for Argument {
    fn from(value: i64) -> Self {
        Self::Long(value)
    }
}

impl From<f64> for Argument {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<&str> for Argument {
    fn from(value: &str) -> Self {
        Self::Text(String::from(value))
    }
}

impl From<String> for Argument {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Vec<String>> for Argument {
    fn from(value: Vec<String>) -> Self {
        Self::TextList(value)
    }
}
