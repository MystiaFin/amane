mod access_point;
mod link;
mod manager;
mod profile;
mod wifi;

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use crate::services::worker;
use crate::{Bus, Service, Signal, Value};

pub use access_point::AccessPoint;
pub use link::Link;

// networkmanager's state numbers for the device finishing or failing to connect
const ACTIVATED_STATE: u32 = 100;
const FAILED_STATE: u32 = 120;

// each connect gets a number, so a slow attempt can't write over a newer one's error
static ATTEMPT: AtomicU64 = AtomicU64::new(0);

/// why joining a wifi network failed
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectError {
    /// there is no wifi device, or networkmanager isn't running
    Unavailable,

    /// networkmanager or d-bus refused the request, with its own message
    Refused(String),

    /// networkmanager tried to join the network and failed
    Failed {
        /// networkmanager's reason code for the failure
        reason: u32,
    },
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => f.write_str("no Wi-Fi device or NetworkManager is available"),
            Self::Refused(message) => write!(f, "the request was refused: {message}"),
            Self::Failed { reason } => match reason {
                7 => f.write_str("the network requires a password"),
                8 => f.write_str("the Wi-Fi supplicant disconnected"),
                9 => f.write_str("the Wi-Fi supplicant configuration failed"),
                10 => f.write_str("the Wi-Fi authentication failed"),
                11 => f.write_str("the Wi-Fi authentication timed out"),
                15 => f.write_str("the DHCP client failed to start"),
                16 | 17 => f.write_str("DHCP failed"),
                53 => f.write_str("the network was not found"),
                _ => write!(f, "the connection failed (reason {reason})"),
            },
        }
    }
}

impl std::error::Error for ConnectError {}

/// the current connection and the wifi networks in range, read from networkmanager once a
/// second
#[derive(Default, PartialEq)]
pub struct Network {
    link: Link,

    // empty on a wired link
    ssid: String,

    // 0 to 100, and 0 on a wired link
    strength: u8,

    wifi_enabled: bool,

    // joining a wifi network that isn't up yet
    connecting: bool,

    // empty without a wifi device, or with the radio off
    access_points: Vec<AccessPoint>,

    // why the last connection attempt failed, cleared by the next connect or disconnect
    error: Option<ConnectError>,
}

/*
 * polled, because the access point's strength
 * changes all the time without a new connection
 */
impl Service for Network {
    fn new() -> Self {
        fetch()
    }

    /*
     * networkmanager is asked outside the lock, so a slow answer never
     * holds up a frame, and nothing is written when nothing changed, so
     * the windows aren't redrawn every second for no reason
     */
    fn listen() {
        loop {
            thread::sleep(Self::interval());

            let fresh = fetch();

            let unchanged = Self::read().same(&fresh);

            if unchanged {
                continue;
            }

            let mut network = Self::write();

            // a connection attempt may have failed while the poll was running
            let error = network.error.take();

            *network = fresh;
            network.error = error;
        }
    }
}

impl Network {
    // compares what the poll reads, leaving out the last connection error
    fn same(&self, other: &Network) -> bool {
        self.link == other.link
            && self.ssid == other.ssid
            && self.strength == other.strength
            && self.wifi_enabled == other.wifi_enabled
            && self.connecting == other.connecting
            && self.access_points == other.access_points
    }

    // clears the last connection error, waking windows only when there was one
    fn clear_error() {
        let mut network = Self::write();

        if network.error.take().is_none() {
            network.quiet();
        }
    }

    /// true when there is any connection
    pub fn connected(&self) -> bool {
        self.link != Link::Offline
    }

    /// the kind of connection: wired, wifi or none
    pub fn link(&self) -> Link {
        self.link
    }

    /// the wifi network's name, empty on a wired connection
    pub fn ssid(&self) -> &str {
        &self.ssid
    }

    /// the wifi signal, 0 to 100, and 0 on a wired connection
    pub fn strength(&self) -> u8 {
        self.strength
    }

    /// false when wifi is turned off
    pub fn wifi_enabled(&self) -> bool {
        self.wifi_enabled
    }

    /// true while joining a network
    pub fn connecting(&self) -> bool {
        self.connecting
    }

    /// the wifi networks in range, empty with no wifi device or with wifi turned off
    pub fn access_points(&self) -> &[AccessPoint] {
        &self.access_points
    }

    /// why the last connection attempt failed, none when it didn't
    ///
    /// cleared by the next `connect` or `disconnect`
    pub fn error(&self) -> Option<&ConnectError> {
        self.error.as_ref()
    }
}

/*
 * these talk to networkmanager right away, and the
 * next update shows what changed
 */
impl Network {
    /// looks for wifi networks, new ones show up in `access_points()` a few seconds later
    pub fn scan() {
        worker::run(|| {
            let Some(device) = wifi::device() else {
                return;
            };

            wifi::scan(&device);
        });
    }

    /// joins a wifi network
    ///
    /// only a new network that is secured needs the password; a failure shows up in `error()`
    pub fn connect(ssid: &str, password: Option<&str>) {
        let ssid = String::from(ssid);
        let password = password.map(String::from);
        let attempt = next_attempt();

        Self::clear_error();

        worker::run(move || join(&ssid, password.as_deref(), attempt));
    }

    /// leaves the current wifi network
    pub fn disconnect() {
        let _ = next_attempt();

        Self::clear_error();

        worker::run(|| {
            let Some(device) = wifi::device() else {
                return;
            };

            wifi::disconnect(&device);
        });
    }

    /// turns wifi on or off
    pub fn set_wifi(enabled: bool) {
        worker::run(move || manager::set_wifi(enabled));
    }
}

/*
 * a saved profile already holds its password, so it is joined as it is;
 * otherwise networkmanager saves a new one, password included
 */
fn join(ssid: &str, password: Option<&str>, attempt: u64) {
    let Some(device) = wifi::device() else {
        finish(attempt, Err(ConnectError::Unavailable));

        return;
    };

    let profile = match profile::find(ssid) {
        Ok(profile) => profile,
        Err(message) => {
            finish(attempt, Err(ConnectError::Refused(message)));

            return;
        }
    };

    // watch before activating, so the first state changes aren't missed
    let signals = Bus::system().signals("org.freedesktop.NetworkManager.Device", "StateChanged");

    let request = match profile {
        Some(profile) => manager::activate(&profile, &device),
        None => {
            let settings = profile::settings(ssid, password);

            manager::add_and_activate(settings, &device)
        }
    };

    if let Err(message) = request {
        finish(attempt, Err(ConnectError::Refused(message)));

        return;
    }

    // waiting for the connection can take seconds, so it runs on its own thread
    thread::spawn(move || {
        let result = wait(signals, &device);

        finish(attempt, result);
    });
}

// waits for the device to either finish joining or fail
fn wait(signals: impl Iterator<Item = Signal>, device: &str) -> Result<(), ConnectError> {
    for signal in signals {
        if signal.path() != device {
            continue;
        }

        let args = signal.arguments();
        if args.len() < 3 {
            continue;
        }

        let state = args[0].number() as u32;
        let reason = args[2].number() as u32;

        match state {
            ACTIVATED_STATE => return Ok(()),
            FAILED_STATE => return Err(ConnectError::Failed { reason }),
            _ => {}
        }
    }

    Err(ConnectError::Unavailable)
}

fn next_attempt() -> u64 {
    ATTEMPT.fetch_add(1, Ordering::Relaxed) + 1
}

// records the result if no newer connect or disconnect has replaced this attempt
fn finish(attempt: u64, result: Result<(), ConnectError>) {
    let mut network = Network::write();

    if attempt != ATTEMPT.load(Ordering::Relaxed) {
        network.quiet();

        return;
    }

    match result {
        Ok(()) => {
            if network.error.take().is_none() {
                network.quiet();
            }
        }
        Err(error) => network.error = Some(error),
    }
}

// the ssid comes as raw bytes, and is almost always utf-8
fn ssid(bytes: &Value) -> String {
    let mut raw = Vec::new();

    for byte in bytes.list() {
        raw.push(byte.number() as u8);
    }

    String::from_utf8_lossy(&raw).into_owned()
}

// asks networkmanager for everything shown, from scratch
fn fetch() -> Network {
    // networks to join are listed even while offline
    let mut network = Network {
        wifi_enabled: manager::wifi_enabled(),
        ..Network::default()
    };

    if let Some(device) = wifi::device() {
        network.access_points = wifi::access_points(&device);
        network.connecting = wifi::connecting(&device);
    }

    if !manager::connected() {
        return network;
    }

    let connection = manager::primary_connection();

    network.link = Link::from_type(connection.get("Type").text());

    if network.link != Link::Wifi {
        return network;
    }

    let access_point = manager::access_point(connection.get("SpecificObject").text());

    network.ssid = ssid(access_point.get("Ssid"));
    network.strength = access_point.get("Strength").number() as u8;

    network
}
