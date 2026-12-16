use std::env;

use amane::{
    App, AuthenticationMessageType, Color, Column, Greetd, GreetdStatus, Parent, Rectangle,
    Service, Text, TextInput, Widget, Window,
};

/*
 * a login greeter: greetd starts it with GREETD_SOCK set. to try it without
 * logging out, run it under greetd's test daemon, which accepts the user
 * "user", the password "password", and then asks for 7 + 2:
 *
 *   fakegreet 'cargo run --example greetd'
 *
 * AMANE_GREETD_COMMAND picks the session it starts, sway by default
 */
fn main() {
    App::new().without_ipc().normal_window("greetd", view).run();
}

fn view() -> Window {
    let greetd = Greetd::read();
    let mut content: Vec<Box<dyn Widget>> = Vec::new();

    if !greetd.connected() {
        content.push(label(greetd.error().unwrap_or("connecting to greetd...")));
        content.push(button("retry", Greetd::connect));
    } else if let Some(message) = greetd.message() {
        content.push(label(message.text()));

        match message.kind() {
            AuthenticationMessageType::Visible => content.push(field(false, Greetd::respond)),
            AuthenticationMessageType::Secret => content.push(field(true, Greetd::respond)),
            // info and error messages only need an acknowledgement
            AuthenticationMessageType::Information | AuthenticationMessageType::Error => {
                content.push(button("ok", Greetd::acknowledge));
            }
        }

        content.push(button("cancel", Greetd::cancel));
    } else {
        match greetd.status() {
            GreetdStatus::Idle => {
                if let Some(error) = greetd.error() {
                    content.push(label(error));
                }
                content.push(label("username"));
                content.push(field(false, Greetd::authenticate));
            }
            GreetdStatus::Authenticating => content.push(label("checking...")),
            GreetdStatus::Authenticated => {
                content.push(label("authenticated"));
                content.push(button("start session", start));
                content.push(button("cancel", Greetd::cancel));
            }
            // greetd keeps the failed session until it is cancelled
            GreetdStatus::AuthenticationFailed | GreetdStatus::SessionFailed => {
                content.push(label(greetd.error().unwrap_or("authentication failed")));
                content.push(button("try again", Greetd::cancel));
            }
            GreetdStatus::Cancelling => content.push(label("cancelling...")),
            GreetdStatus::StartingSession => content.push(label("starting session...")),
            // greetd runs the session once the greeter exits
            GreetdStatus::SessionStarted => std::process::exit(0),
        }
    }

    Window::new().title("greetd").size(400.0, 300.0).child(
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .fill("#1e1e2e")
            .padding(24.0)
            .child(Column::new(content).gap(12.0)),
    )
}

fn start() {
    let command = env::var("AMANE_GREETD_COMMAND").unwrap_or_else(|_| String::from("sway"));

    Greetd::start_session(command.split_whitespace(), ["XDG_SESSION_TYPE=wayland"]);
}

fn label(text: &str) -> Box<dyn Widget> {
    Box::new(Text::new(text).color(Color::WHITE))
}

// one field for every prompt, emptied after each answer
fn field(secret: bool, submit: fn(String)) -> Box<dyn Widget> {
    let mut input = TextInput::new("greetd-input")
        .focused()
        .on_submit(move |text| {
            submit(text);
            TextInput::set_text("greetd-input", "");
        });

    if secret {
        input = input.password();
    }

    Box::new(
        Rectangle::new()
            .width(300.0)
            .height(40.0)
            .fill(Color::WHITE)
            .padding(8.0)
            .child(input),
    )
}

fn button(text: &str, click: fn()) -> Box<dyn Widget> {
    Box::new(
        Rectangle::new()
            .width(300.0)
            .height(40.0)
            .fill("#cdd6f4")
            .padding(8.0)
            .child(Text::new(text))
            .on_click(move |_| click()),
    )
}
