use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::prelude::*;
use ratatui::widgets::Block;
use ratatui::DefaultTerminal;

#[derive(Default)]
pub struct MainMenu {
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

    fn handle_events(&mut self) -> std::io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.is_press() && key.code == KeyCode::Char('q') {
                self.exit = true;
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let full = frame.area();
        let [_, menu_field, _] = Layout::horizontal([Constraint::Fill(1); 3]).areas(full);
        let [_, title, browse, host, options, _] =
            Layout::vertical([Constraint::Fill(1); 6]).areas(menu_field);

        frame.render_widget(Block::bordered().title("Main Menu"), title);

        frame.render_widget(Block::bordered().title("Browse"), browse);
        frame.render_widget(Block::bordered().title("Host"), host);
        frame.render_widget(Block::bordered().title("Options"), options);
    }
}
