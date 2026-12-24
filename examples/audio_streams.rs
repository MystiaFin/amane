use amane::{
    App, Button, Color, Column, Layer, LayerWindow, Parent, Rectangle, Scroll, ScrollArea, Service,
    Stream, Streams, Text, Vertical, Widget,
};

// click a stream to mute it, scroll over it to change its volume
fn main() {
    App::new().window(view).run();
}

fn view() -> LayerWindow {
    let streams = Streams::read();

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();

    for stream in streams.list() {
        rows.push(Box::new(row(stream)));
    }

    if rows.is_empty() {
        rows.push(Box::new(
            Text::new("No audio playing").size(16.0).color(Color::WHITE),
        ));
    }

    LayerWindow::new()
        .width(380.0)
        .height(420.0)
        .anchor_vertical(Vertical::Top)
        .layer(Layer::Top)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill("#1e1e2e")
                .child(ScrollArea::new("audio_streams", Column::new(rows))),
        )
}

fn row(stream: &Stream) -> Rectangle {
    let clicked = stream.clone();
    let index = stream.index();

    let title = if stream.title().is_empty() {
        "audio"
    } else {
        stream.title()
    };

    let label = format!(
        "{} · {} · {}%{}",
        stream.application(),
        title,
        stream.volume(),
        if stream.muted() { " · muted" } else { "" },
    );

    Rectangle::new()
        .width(360.0)
        .height(44.0)
        .fill(if stream.muted() { "#3a2730" } else { "#313244" })
        .on_click(move |_: Button| clicked.toggle_mute())
        .on_scroll(move |scroll: Scroll| scrolled(index, scroll))
        .child(Text::new(label).size(14.0).color(Color::WHITE))
}

fn scrolled(index: u32, scroll: Scroll) {
    let streams = Streams::read();

    let Some(stream) = streams.list().iter().find(|stream| stream.index() == index) else {
        return;
    };

    let volume = i32::from(stream.volume());

    let step = if scroll.y < 0.0 { 5 } else { -5 };

    let changed = (volume + step).clamp(0, 100);

    stream.set_volume(changed as u8);
}
