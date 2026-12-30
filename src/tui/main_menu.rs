use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::layout::Flex;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Paragraph};
use ratatui::DefaultTerminal;

use crate::tui::options::OptionsMenu;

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
                        Button::Options => OptionsMenu::run()?,
                    },
                    _ => (),
                }
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let full = frame.area();
        let [menu_field] = Layout::horizontal([Constraint::Length(24)])
            .flex(Flex::Center)
            .areas(full);
        let [title, browse, host, join, options] = Layout::vertical([Constraint::Length(3); 5])
            .flex(Flex::Center)
            .areas(menu_field);

        frame.render_widget(Block::bordered().title("RUSTBU"), title);

        let mut button = |b: Button, name: &'static str, area: Rect| {
            let color = if BUTTONS[self.selected] == b {
                Color::Yellow
            } else {
                Color::Reset
            };
            let block = Block::bordered().border_style(color);
            let text_area = block.inner(area).centered_vertically(Constraint::Length(1));

            frame.render_widget(block, area);
            frame.render_widget(Paragraph::new(name).fg(Color::Red).centered(), text_area);
        };

        button(Button::Browse, "Browse", browse);
        button(Button::Host, "Host", host);
        button(Button::Join, "Join", join);
        button(Button::Options, "Options", options);
    }
}
