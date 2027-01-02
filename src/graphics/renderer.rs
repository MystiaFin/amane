mod command;
mod effect;
mod shape;
mod text;

use super::{Area, Corners, Transform};

pub use command::Command;
pub use effect::VALUE_ROWS;

/*
 * collects what widgets draw as commands,
 * so no part of amane outside the gpu backend knows how drawing is done
 */
pub struct Renderer {
    commands: Vec<Command>,
    transform: Transform,
}

impl Renderer {
    pub fn new(scale: f32) -> Self {
        // widgets measure in logical pixels, the buffer in real ones
        let horizontal_scale = scale;
        let vertical_scale = scale;

        let transform = Transform::from_scale(horizontal_scale, vertical_scale);

        Self {
            commands: Vec::new(),
            transform,
        }
    }

    pub fn finish(self) -> Vec<Command> {
        self.commands
    }

    pub fn group(&self) -> Self {
        Self {
            commands: Vec::new(),
            transform: self.transform,
        }
    }

    pub fn blend(&mut self, group: Renderer, opacity: f32) {
        // rendering an invisible object is a waste of resource
        if opacity <= 0.0 {
            return;
        }

        let cuts = group
            .commands
            .iter()
            .any(|command| matches!(command, Command::Cut { .. }));

        // a plain group draws the same inline, and only a separate group costs the gpu extra
        if opacity == 1.0 && !cuts {
            self.commands.extend(group.commands);

            return;
        }

        self.commands.push(Command::Group {
            commands: group.commands,
            opacity,
        });
    }

    // what the group drew only shows inside the rounded rectangle
    pub fn clip(&mut self, group: Renderer, area: Area, radius: Corners) {
        // an empty rectangle shows none of the group
        if area.width <= 0.0 || area.height <= 0.0 {
            return;
        }

        self.commands.push(Command::Clip {
            area,
            radius,
            transform: self.transform,
            commands: group.commands,
        });
    }

    // everything drawn inside goes through the local transform before the renderer's own
    pub fn transformed(&mut self, local: Transform, draw: impl FnOnce(&mut Renderer)) {
        let outer = self.transform;

        self.transform = local.post_concat(outer);

        draw(self);

        self.transform = outer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scale::ScaleFactor;
    use crate::{Center, Color, Parent, Rectangle, Text};

    #[test]
    fn frames_combine_global_and_output_scales_in_drawing() {
        let root = Rectangle::new()
            .width(Parent)
            .height(Parent)
            .fill(Color::BLUE);
        let frame = crate::frame::build(&root, 300, 150, 1.25, ScaleFactor::new(1.5));
        let commands = frame.renderer.finish();
        let Command::Rectangle {
            area, transform, ..
        } = commands[0]
        else {
            panic!("expected a rectangle");
        };

        assert_eq!(area, Area::new(0.0, 0.0, 200.0, 100.0));
        assert_eq!(transform.map(area.width, area.height), (375.0, 187.5));
    }

    // the first letter's x on each line, top to bottom
    fn line_starts(text: &Text, width: u32) -> Vec<f32> {
        let frame = crate::frame::build(text, width, 200, 1.0, ScaleFactor::default());

        let mut lines: Vec<(f32, f32)> = Vec::new();

        for command in frame.renderer.finish() {
            let Command::Glyph { x, y, .. } = command else {
                continue;
            };

            match lines.iter_mut().find(|(line_y, _)| *line_y == y) {
                Some((_, first)) => *first = first.min(x),
                None => lines.push((y, x)),
            }
        }

        lines.into_iter().map(|(_, x)| x).collect()
    }

    #[test]
    fn wrapped_text_centers_its_lines_in_its_width() {
        let content = "aaa\nbbbbbbbbbbbb";

        let centered = line_starts(&Text::new(content).wrap().align(Center), 300);

        assert_eq!(centered.len(), 2);
        assert!(centered.iter().all(|&x| x > 0.0));
        assert!(centered[0] > centered[1]);

        let left = line_starts(&Text::new(content).wrap(), 300);

        assert_eq!(left, vec![0.0, 0.0]);
    }
}
