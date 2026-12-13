# Clipboard

`Clipboard` keeps a history of the text you copy, from any program in your Wayland session. Copy something in Firefox, a terminal, or a text editor, and it appears at the top of the list.

Amane starts watching the clipboard the first time something reads `Clipboard`, and keeps watching until the shell exits, even if that window closes. Read it in a view that's open when the shell starts, so you don't miss copies made before the first read.

## A history list

```rust
use amane::{App, Clipboard, Column, LayerWindow, ScrollArea, Service, Text, Widget};

fn main() {
    App::new().window(view).run();
}

fn view() -> LayerWindow {
    let clipboard = Clipboard::read();

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();

    for item in clipboard.items() {
        rows.push(Box::new(Text::new(item.as_str()).elide()));
    }

    LayerWindow::new()
        .width(300.0)
        .height(400.0)
        .child(ScrollArea::new("clipboard", Column::new(rows)))
}
```

The list is empty until you copy something. Try it with:

```sh
echo "hello from amane" | wl-copy
```

## What gets recorded

- **Text only.** Images, file lists, and other formats are ignored.
- **The regular clipboard, not the primary selection.** The middle-click paste buffer is not watched.
- **Newest first.** `items()` gives the most recent copy first.
- **No immediate repeats.** If the newest entry is already the text you copied, it isn't added again.
- **The last 100.** Older entries fall off the end.

## Reading the history

| Function | Gives |
|---|---|
| `items()` | every stored text, newest first, as a `&[String]` |

Read it in a view like any other Service: the window redraws by itself when the clipboard changes.

## Where the history lives

The list is saved after every change and loaded again when the shell starts, so it survives restarts. It lives at:

```
$XDG_STATE_HOME/amane/clipboard.json
```

When `XDG_STATE_HOME` is unset, that's `~/.local/state/amane/clipboard.json`.

The file is created readable only by your user, because clipboard text can hold passwords. It isn't encrypted, and anything you copy as text is kept, including text a password manager puts on the clipboard.

To clear the history, stop the shell and delete the file. Deleting it while the shell runs only clears the file until the next copy, because Amane still has the list in memory.
