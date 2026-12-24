use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::subscribe::InterestMaskSet;
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::operation::{self, Operation};
use libpulse_binding::volume::{ChannelVolumes, Volume};

use crate::services::audio::streams::Stream;

#[derive(Clone, Copy)]
pub enum Device {
    // speakers or headphones
    Output,

    // the microphone
    Input,
}

impl Device {
    // pulse resolves these to whatever device is the default right now
    fn name(self) -> &'static str {
        match self {
            Device::Output => "@DEFAULT_SINK@",
            Device::Input => "@DEFAULT_SOURCE@",
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Level {
    // 0 to 100
    pub volume: u8,

    pub muted: bool,
}

// what pulse reports for a default device, before converting to percent
#[derive(Clone, Copy)]
pub(crate) struct Levels {
    volumes: ChannelVolumes,
    muted: bool,
}

// how long to wait before trying the sound server again while it is down
const RETRY: Duration = Duration::from_secs(5);

thread_local! {
    // pulse objects can't move between threads, so each thread opens its own
    static CONNECTION: RefCell<Option<Connection>> = const { RefCell::new(None) };
}

/*
 * runs work on this thread's connection, opened again when the sound server
 * went away, like when it restarts; with no sound server work gets the default
 */
pub(crate) fn with_connection<T: Default>(work: impl FnOnce(&mut Connection) -> T) -> T {
    CONNECTION.with_borrow_mut(|slot| {
        let alive = slot.as_ref().is_some_and(Connection::ready);

        if !alive {
            *slot = Connection::open();
        }

        let Some(connection) = slot else {
            return T::default();
        };

        work(connection)
    })
}

pub fn read(device: Device) -> Level {
    with_connection(|connection| {
        let Some(levels) = connection.levels(device) else {
            return Level::default();
        };

        Level {
            volume: percent(levels.volumes.avg()),
            muted: levels.muted,
        }
    })
}

pub fn set_volume(device: Device, volume: u8) {
    with_connection(|connection| {
        let Some(levels) = connection.levels(device) else {
            return;
        };

        // every channel gets the same level, like a single volume slider does
        let mut volumes = levels.volumes;
        let channels = volumes.len();

        volumes.set(channels, level(volume));

        let mut introspect = connection.context.introspect();

        let operation = match device {
            Device::Output => introspect.set_sink_volume_by_name(device.name(), &volumes, None),
            Device::Input => introspect.set_source_volume_by_name(device.name(), &volumes, None),
        };

        connection.wait(operation);
    });
}

pub fn set_muted(device: Device, muted: bool) {
    with_connection(|connection| {
        let mut introspect = connection.context.introspect();

        let operation = match device {
            Device::Output => introspect.set_sink_mute_by_name(device.name(), muted, None),
            Device::Input => introspect.set_source_mute_by_name(device.name(), muted, None),
        };

        connection.wait(operation);
    });
}

// reads the current state before flipping it, so quick clicks still toggle
pub fn toggle_stream_mute(index: u32) {
    with_connection(|connection| {
        let Some(levels) = connection.stream_volume(index) else {
            return;
        };

        let mut introspect = connection.context.introspect();

        let operation = introspect.set_sink_input_mute(index, !levels.muted, None);

        connection.wait(operation);
    });
}

/*
 * calls changed after every change to an output, an input or the
 * default choice, and never returns; it keeps its own
 * connection, so changed can still use read()
 */
pub fn watch(mut changed: impl FnMut()) {
    loop {
        if let Some(connection) = Connection::open() {
            let interests =
                InterestMaskSet::SINK | InterestMaskSet::SOURCE | InterestMaskSet::SERVER;
            follow(connection, interests, &mut changed);
        }

        // the sound server is down or restarting, so it is tried again after a pause
        thread::sleep(RETRY);
    }
}

pub fn watch_streams(mut changed: impl FnMut()) {
    loop {
        if let Some(connection) = Connection::open() {
            let interests = InterestMaskSet::SINK_INPUT | InterestMaskSet::SERVER;
            follow(connection, interests, &mut changed);
        }

        // the sound server is down or restarting, so it is tried again after a pause
        thread::sleep(RETRY);
    }
}

pub fn set_stream_volume(volume: u8, index: u32) {
    with_connection(|connection| {
        let Some(levels) = connection.stream_volume(index) else {
            return;
        };

        // every channel gets the same level, like a single volume slider does
        let mut volumes = levels.volumes;
        let channels = volumes.len();

        volumes.set(channels, stream_level(volume));
        let mut introspect = connection.context.introspect();

        let operation = introspect.set_sink_input_volume(index, &volumes, None);

        connection.wait(operation);
    });
}

// returns once the connection breaks
fn follow(mut connection: Connection, interests: InterestMaskSet, changed: &mut impl FnMut()) {
    let dirty = Rc::new(Cell::new(false));
    let marked = Rc::clone(&dirty);

    /*
     * pulse can't answer questions from inside its own callback,
     * so the callback only marks the change and the loop reacts
     */
    connection
        .context
        .set_subscribe_callback(Some(Box::new(move |_, _, _| marked.set(true))));

    connection.context.subscribe(interests, |_| {});

    // a new connection may come after a restart that changed the levels
    changed();

    while connection.iterate() {
        if dirty.replace(false) {
            changed();
        }
    }
}

pub(crate) struct Connection {
    mainloop: Mainloop,
    context: Context,
}

impl Connection {
    // none when the sound server can't be reached
    fn open() -> Option<Self> {
        let mainloop = Mainloop::new()?;

        let mut context = Context::new(&mainloop, "amane")?;

        context.connect(None, FlagSet::NOFLAGS, None).ok()?;

        let mut connection = Self { mainloop, context };

        loop {
            if !connection.iterate() {
                return None;
            }

            match connection.context.get_state() {
                State::Ready => return Some(connection),
                State::Failed | State::Terminated => return None,
                _ => {}
            }
        }
    }

    // none when there is no such device at all
    fn levels(&mut self, device: Device) -> Option<Levels> {
        let found = Rc::new(Cell::new(None));
        let slot = Rc::clone(&found);

        let introspect = self.context.introspect();

        // outputs and inputs come back as different types, so each gets its own callback
        match device {
            Device::Output => {
                let operation = introspect.get_sink_info_by_name(device.name(), move |result| {
                    let ListResult::Item(sink) = result else {
                        return;
                    };

                    slot.set(Some(Levels {
                        volumes: sink.volume,
                        muted: sink.mute,
                    }));
                });

                self.wait(operation);
            }

            Device::Input => {
                let operation = introspect.get_source_info_by_name(device.name(), move |result| {
                    let ListResult::Item(source) = result else {
                        return;
                    };

                    slot.set(Some(Levels {
                        volumes: source.volume,
                        muted: source.mute,
                    }));
                });

                self.wait(operation);
            }
        }

        found.take()
    }

    // blocks until pulse has answered
    fn wait<F: ?Sized>(&mut self, operation: Operation<F>) {
        while operation.get_state() == operation::State::Running {
            if !self.iterate() {
                return;
            }
        }
    }

    fn ready(&self) -> bool {
        self.context.get_state() == State::Ready
    }

    // false once the connection to the sound server is broken
    fn iterate(&mut self) -> bool {
        let result = self.mainloop.iterate(true);

        matches!(result, IterateResult::Success(_))
    }

    pub fn streams(&mut self) -> Vec<Stream> {
        let found = Rc::new(RefCell::new(Vec::new()));
        let slot = Rc::clone(&found);
        let introspect = self.context.introspect();

        let operation = introspect.get_sink_input_info_list(move |result| {
            let ListResult::Item(info) = result else {
                return;
            };

            let application = info
                .proplist
                .get_str("application.name")
                .or_else(|| info.proplist.get_str("application.process.binary"))
                .or_else(|| info.proplist.get_str("media.name"))
                .unwrap_or_else(|| String::from("Unknown application"));

            let title = info.proplist.get_str("media.name").unwrap_or_default();

            slot.borrow_mut().push(Stream {
                index: info.index,
                application,
                title,
                volume: percent(info.volume.avg()),
                muted: info.mute,
                corked: info.corked,
                has_volume: info.has_volume,
            });
        });

        self.wait(operation);

        Rc::try_unwrap(found)
            .map(RefCell::into_inner)
            .unwrap_or_default()
    }

    pub(crate) fn stream_volume(&mut self, index: u32) -> Option<Levels> {
        let found = Rc::new(Cell::new(None));
        let slot = Rc::clone(&found);

        let introspect = self.context.introspect();

        let operation = introspect.get_sink_input_info(index, move |result| {
            let ListResult::Item(info) = result else {
                return;
            };

            slot.set(Some(Levels {
                volumes: info.volume,
                muted: info.mute,
            }));
        });

        self.wait(operation);

        found.take()
    }
}

// pulse counts volume with 100% at Volume::NORMAL
fn percent(volume: Volume) -> u8 {
    let level = u64::from(volume.0);
    let normal = u64::from(Volume::NORMAL.0);

    let rounded = (level * 100 + normal / 2) / normal;

    rounded.min(100) as u8
}

fn level(percent: u8) -> Volume {
    let normal = Volume::NORMAL.0;

    Volume(u32::from(percent) * normal / 100)
}

// a stream slider stops at 100, like the default device slider
fn stream_level(percent: u8) -> Volume {
    level(percent.min(100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_volume_stops_at_100_percent() {
        assert_eq!(stream_level(255), stream_level(100));
    }

    #[test]
    fn stream_volume_keeps_levels_below_100() {
        assert_eq!(stream_level(35), level(35));
    }
}
