# Audio

`Audio` reads and controls the volume of your default speaker and microphone. It talks to PulseAudio, which also covers PipeWire through `pipewire-pulse`, the default on most distributions.

It doesn't poll. The sound server announces every change, so the bar updates as soon as you press a volume key.

## A volume widget

Scroll to change the volume, click to mute:

```rust
use amane::{App, Audio, Button, LayerWindow, Parent, Rectangle, Scroll, Service, Text};

fn main() {
    App::new().window(view).run();
}

fn view() -> LayerWindow {
    let audio = Audio::read();

    let label = if audio.muted() {
        String::from("muted")
    } else {
        format!("volume {}%", audio.volume())
    };

    LayerWindow::new().width(200.0).height(30.0).child(
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .on_click(clicked)
            .on_scroll(scrolled)
            .child(Text::new(label)),
    )
}

fn clicked(_: Button) {
    Audio::toggle_mute();
}

// each wheel step moves the volume by 5
fn scrolled(scroll: Scroll) {
    let volume = i32::from(Audio::read().volume());

    let step = if scroll.y < 0.0 { 5 } else { -5 };

    let changed = (volume + step).clamp(0, 100);

    Audio::set_volume(changed as u8);
}
```

## Per-app volume

`Audio` controls the default speaker. To control individual programs, use `Streams`. It lists the playback streams the sound server knows about, and it updates when streams appear, disappear, or change.

PulseAudio calls these **sink inputs**. One program can have several streams: a browser may have one for each tab that is playing, and a game may have separate music and voice streams. `Streams` exposes streams rather than programs. If you want one row per program, group the list by `application()`.

```rust
use amane::{Service, Streams};

fn stream_labels() -> Vec<String> {
    Streams::read()
        .list()
        .iter()
        .map(|stream| {
            format!(
                "{} · {} · {}%",
                stream.application(),
                stream.title(),
                stream.volume(),
            )
        })
        .collect()
}
```

Each `Stream` has these accessors:

| Function | Gives |
|---|---|
| `index()` | the sound server's identifier for this stream |
| `application()` | the program name, like "Firefox" |
| `title()` | the media title, or an empty string when it has none |
| `volume()` | volume, 0 to 100 |
| `muted()` | `true` when the stream is muted |
| `corked()` | `true` when the stream is paused or idle |
| `has_volume()` | `false` when the stream does not support volume control |

To change a stream, call `set_volume(volume)` or `toggle_mute()` on it from an input handler. Like the default-volume controls, they run on a background thread, and the new value appears when the sound server announces it:

```rust
stream.set_volume(50); // anything above 100 is treated as 100
stream.toggle_mute();
```

The mute toggle reads the stream's current state first, so clicking twice quickly still toggles twice.

## Reference

| Function | Gives or does |
|---|---|
| `volume()` | speaker volume, 0 to 100 |
| `muted()` | `true` when the speaker is muted |
| `microphone_volume()` | microphone volume, 0 to 100 |
| `microphone_muted()` | `true` when the microphone is muted |
| `Audio::set_volume(volume)` | sets the speaker volume, 0 to 100 |
| `Audio::toggle_mute()` | mutes or unmutes the speaker |
| `Audio::set_microphone_volume(volume)` | sets the microphone volume, 0 to 100 |
| `Audio::toggle_microphone_mute()` | mutes or unmutes the microphone |

"Speaker" and "microphone" mean your default output and input devices. When you switch the default, for example by plugging in headphones, `Audio` follows.

The control functions run on a background thread, so a slow sound server never freezes the shell. The new value shows up when the sound server announces it, usually right away.
