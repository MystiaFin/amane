mod persistence;

use std::io::Read;

use wl_clipboard_rs::{
    paste::{self, MimeType, Seat},
    watch::{ClipboardEvent, ClipboardType, Watcher},
};

use crate::{
    Service,
    services::clipboard::persistence::{load, save},
};

const ITEM_LIMIT: usize = 100;

pub struct Clipboard {
    items: Vec<String>,
}

impl Clipboard {
    pub fn items(&self) -> &[String] {
        &self.items
    }
}
impl Service for Clipboard {
    fn new() -> Self {
        Self { items: load() }
    }

    fn listen() {
        let Some(mut watcher) = Watcher::new(ClipboardType::Regular, Seat::Unspecified).ok() else {
            return;
        };

        while let Ok(Some(event)) = watcher.next_event() {
            let ClipboardEvent::Changed {
                mut offer,
                mime_types,
                ..
            } = event
            else {
                continue;
            };

            let Some(mime) = paste::select_mime_type(mime_types, MimeType::Text) else {
                continue;
            };

            let Ok(mut pipe) = offer.receive(&mime) else {
                continue;
            };

            let mut text = String::new();
            if pipe.read_to_string(&mut text).is_err() || text.is_empty() {
                continue;
            }

            let mut service = Self::write();

            if service.items.first().map(|i| i.as_str()) == Some(&text) {
                service.quiet();
                continue;
            }

            service.items.insert(0, text);
            service.items.truncate(ITEM_LIMIT);
            service.items();
            save(&service.items);
        }
    }
}
