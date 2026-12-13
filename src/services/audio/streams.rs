use crate::{
    Service,
    services::{
        audio::pulse::{self, set_stream_volume, toggle_stream_mute, with_connection},
        worker,
    },
};

pub struct Streams {
    list: Vec<Stream>,
}

impl Service for Streams {
    fn new() -> Self {
        Self {
            list: sorted(streams()),
        }
    }

    fn update(&mut self) -> bool {
        self.replace(streams())
    }

    fn listen() {
        pulse::watch_streams(|| {
            let mut streams = Self::write();

            if !streams.update() {
                streams.quiet();
            }
        });
    }
}

impl Streams {
    pub fn list(&self) -> &[Stream] {
        &self.list
    }

    fn replace(&mut self, list: Vec<Stream>) -> bool {
        let list = sorted(list);

        if self.list == list {
            return false;
        }

        self.list = list;
        true
    }
}

fn sorted(mut list: Vec<Stream>) -> Vec<Stream> {
    list.sort();
    list
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stream {
    pub(crate) index: u32,

    pub(crate) application: String,
    pub(crate) title: String,
    pub(crate) volume: u8,
    pub(crate) muted: bool,
    pub(crate) corked: bool,
    pub(crate) has_volume: bool,
}

impl Stream {
    pub fn index(&self) -> u32 {
        self.index
    }
    pub fn application(&self) -> &str {
        &self.application
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn volume(&self) -> u8 {
        self.volume
    }
    pub fn muted(&self) -> bool {
        self.muted
    }
    pub fn corked(&self) -> bool {
        self.corked
    }
    pub fn has_volume(&self) -> bool {
        self.has_volume
    }
    pub fn set_volume(&self, volume: u8) {
        let index = self.index;

        worker::run(move || set_stream_volume(volume, index));
    }
    pub fn toggle_mute(&self) {
        let index = self.index;

        worker::run(move || toggle_stream_mute(index));
    }
}

pub fn streams() -> Vec<Stream> {
    with_connection(|connection| connection.streams())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(index: u32, application: &str, volume: u8) -> Stream {
        Stream {
            index,
            application: String::from(application),
            title: String::from("a track"),
            volume,
            muted: false,
            corked: false,
            has_volume: true,
        }
    }

    #[test]
    fn sorts_streams_by_index() {
        let list = sorted(vec![stream(2, "b", 20), stream(1, "a", 10)]);

        let indexes: Vec<u32> = list.iter().map(Stream::index).collect();

        assert_eq!(indexes, [1, 2]);
    }

    #[test]
    fn replacing_the_same_list_does_not_redraw() {
        let mut streams = Streams {
            list: sorted(vec![stream(1, "firefox", 50)]),
        };

        assert!(!streams.replace(vec![stream(1, "firefox", 50)]));
    }

    #[test]
    fn replacing_a_changed_list_redraws() {
        let mut streams = Streams {
            list: sorted(vec![stream(1, "firefox", 50)]),
        };

        assert!(streams.replace(vec![stream(1, "firefox", 60)]));
        assert_eq!(streams.list()[0].volume(), 60);
    }

    #[test]
    fn replacing_after_a_stream_closes_redraws() {
        let mut streams = Streams {
            list: sorted(vec![stream(1, "firefox", 50), stream(2, "music", 30)]),
        };

        assert!(streams.replace(vec![stream(1, "firefox", 50)]));
        assert_eq!(streams.list().len(), 1);
    }
}
