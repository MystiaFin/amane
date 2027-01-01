# Clipboard

`Clipboard` keeps a history of the text you copy in any app, can type an old entry back into the app that has focus, and can put text on the clipboard itself. Use it to build a clipboard manager.

## A history window

```rust
use amane::{
    App, Clipboard, Color, Column, Horizontal, Layer, LayerWindow, Parent, Rectangle, Service,
    Text, Vertical, Widget,
};

fn main() {
    App::new().window(view).run();
}

fn view() -> LayerWindow {
    let clipboard = Clipboard::read();

    let mut rows = Vec::new();

    for text in clipboard.list() {
        rows.push(row(text));
    }

    LayerWindow::new()
        .width(400.0)
        .height(600.0)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Right)
        .layer(Layer::Top)
        .child(Column::new(rows).gap(8.0))
}

fn row(text: &str) -> Box<dyn Widget> {
    let entry = String::from(text);

    Box::new(
        Rectangle::new()
            .width(Parent)
            .height(40.0)
            .fill(Color::BLUE)
            .on_click(move |_| Clipboard::paste(&entry))
            .child(Text::new(text).size(16.0).color(Color::WHITE).elide()),
    )
}
```

Copy some text in any app, and it shows up at the top. Click a row to type it into the app that has focus.

## Copying text

`Clipboard::copy(text)` puts text on the system clipboard, replacing what was there. Other apps can paste it as usual, and it shows up at the top of the list:

```rust
use amane::{App, Button, Clipboard, LayerWindow, Parent, Rectangle, Text};

fn main() {
    App::new().window(view).run();
}

fn view() -> LayerWindow {
    LayerWindow::new().width(120.0).height(30.0).child(
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .on_click(clicked)
            .child(Text::new("copy")),
    )
}

fn clicked(_: Button) {
    Clipboard::copy("hello from amane");
}
```

It works without focus, so a button in your shell can copy text while another window is active. Capture a `String` in the click handler if the text isn't a literal.

## Reference

| Function | Gives or does |
|---|---|
| `list()` | every copied text, newest first |
| `Clipboard::paste(text)` | types `text` into the app that has focus |
| `Clipboard::copy(text)` | puts `text` on the system clipboard |

`paste` and `copy` take no `self`, so call them as `Clipboard::paste(...)` and `Clipboard::copy(...)` without reading the Service first.

## The history

- It keeps the last 100 copies. Older ones fall off the end.
- Copying a text that is already in the list moves it to the top instead of adding it twice.
- Only text is kept. Empty copies are skipped.
- It lives in memory only, so it's lost when the shell stops.

Reading and writing the clipboard needs the `ext-data-control-v1` protocol. Without it, `list()` stays empty and `copy` does nothing.

## When a paste does nothing

`Clipboard::paste` types the text through the `input-method-v2` protocol, the same one fcitx5 and ibus use. The paste is skipped without an error when:

- the compositor doesn't support `input-method-v2`
- the text is longer than 4000 bytes, because one Wayland message has to fit in 4096 bytes
- fcitx5 or ibus is running and holds the input method slot
- no text box in the focused app is ready to be typed into

If you call `paste` again before the first one is typed, the second text replaces the first.
