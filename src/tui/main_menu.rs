use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::prelude::*;
use ratatui::widgets::Block;
use ratatui::DefaultTerminal;

use crate::tui::options;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Button {
    Browse,
    Host,
    Join,
    Options,
}

const BUTTONS: [Button; 4] = [Button::Browse, Button::Host, Button::Join, Button::Options];

#[derive(Default)]
pub struct MainMenu {
    selected: usize,
    exit: bool,
}

impl MainMenu {
    pub fn run() -> std::io::Result<()> {
        ratatui::run(|terminal| MainMenu::default().main_loop(terminal))
    }

    fn main_loop(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn move_select(&mut self, d: i8) {
        self.selected = (self.selected as i8 + d).rem_euclid(BUTTONS.len() as i8) as usize;
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.is_press() {
                match key.code {
                    KeyCode::Char('q') => self.exit = true,
                    KeyCode::Up | KeyCode::Char('k') => self.move_select(-1),
                    KeyCode::Down | KeyCode::Char('j') => self.move_select(1),
                    KeyCode::Enter => match BUTTONS[self.selected] {
                        Button::Browse => todo!(),
                        Button::Host => todo!(),
                        Button::Join => todo!(),
                        Button::Options => todo!(), //Options::default().main_loop(terminal)?,
                    },
                    _ => (),
                }
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let full = frame.area();
        let [_, menu_field, _] = Layout::horizontal([Constraint::Fill(1); 3]).areas(full);
        let [_, title, browse, host, join, options, _] =
            Layout::vertical([Constraint::Fill(1); 7]).areas(menu_field);

        frame.render_widget(Block::bordered().title("Main Menu"), title);

        let button = |b: Button, name: &'static str| {
            let color = if BUTTONS[self.selected] == b {
                Color::Green
            } else {
                Color::Reset
            };
            Block::bordered().title(name).bg(color)
        };

        frame.render_widget(button(Button::Browse, "Browse"), browse);
        frame.render_widget(button(Button::Host, "Host"), host);
        frame.render_widget(button(Button::Join, "Join"), join);
        frame.render_widget(button(Button::Options, "Options"), options);
    }
}
