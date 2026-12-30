use ratatui::crossterm::event::{self, Event /*, KeyCode*/};
use ratatui::prelude::*;
use ratatui::widgets::Block;
use ratatui::DefaultTerminal;

#[derive(Default)]
pub struct OptionsMenu {
    _selected: usize,
    exit: bool,
}

impl OptionsMenu {
    pub fn run() -> std::io::Result<()> {
        ratatui::run(|terminal| OptionsMenu::default().main_loop(terminal))
    }

    fn main_loop(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.is_press() {
                match key.code {
                    _ => unimplemented!() 
                }
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let full = frame.area();

        frame.render_widget(Block::bordered().title("Options"), full);
    }

    //TODO:
    //Set name; String
    //Layout style: bool,
    //Board Colours: bool,
    //Set server: String [Edit field to a host URL, default should be rustbu.dev or whatever when I
    //get a server up and running, but allows one to change to private hosts.]
}

