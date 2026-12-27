use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::prelude::*;
use ratatui::widgets::{Block, BorderType};
use ratatui::DefaultTerminal;

#[derive(Default)]
pub struct Scratch {
    exit: bool,
}

impl Scratch {
    pub fn run() -> std::io::Result<()> {
        ratatui::run(|terminal| Scratch::default().main_loop(terminal))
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
        let full = self.square_helper(frame.area());
        let [left, right] = Layout::horizontal([Constraint::Fill(1); 2]).areas(full);
        let [top_left, bottom_left] = Layout::vertical([Constraint::Fill(1); 2]).areas(left);
        let [top_right, bottom_right] = Layout::vertical([Constraint::Fill(1); 2]).areas(right);
        let areas = [&top_left, &bottom_left, &top_right, &bottom_right];

        frame.render_widget(Block::bordered().title("Top Left Block"), full);
        frame.render_widget(Block::bordered().border_type(BorderType::QuadrantOutside).bg(Color::Rgb(100, 3, 10)), top_left);
        frame.render_widget(Block::bordered(), bottom_left);
        frame.render_widget(Block::bordered(), top_right);
        frame.render_widget(Block::bordered(), bottom_right);
    }

    fn square_helper(&self, area: Rect) -> Rect {
        let h = area.height.min(area.width / 2);
        let w = h * 2;
        Rect {
            x: area.x + (area.width - w) / 2,
            y: area.y + (area.height - h) / 2,
            width: w,
            height: h,
        }
    }
}
