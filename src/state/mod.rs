use color_eyre::Result;
use color_eyre::eyre::{WrapErr};
use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::style::Stylize;
use ratatui::{DefaultTerminal, Frame};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::symbols::border;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Paragraph, Widget};

#[derive(Debug, Default)]
pub struct App {
  pub counter: u8,
  pub exit: bool,
}

impl App {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn tick(&self) {}


  pub fn decrement_counter(&mut self) {
    if let Some(counter) = self.counter.checked_sub(1) {
      self.counter = counter;
    }
  }
  pub fn increment_counter(&mut self){
    if let Some(counter) = self.counter.checked_add(1) {
      self.counter = counter;
    }
  }
  pub fn exit(&mut self) {
    self.exit = true;
  }
}

impl Widget for &App {
  fn render(self, area: Rect, buf: &mut Buffer) {
    let title = Line::from(" Counter App ".bold());
    let instructions = Line::from(vec![
      " Decrement ".into(),
      " <left> ".blue().bold(),
      " Increment ".into(),
      " <right> ".blue().bold(),
      " Quit ".into(),
      "<Q> ".blue().bold(),
    ]);

    let block = Block::bordered()
      .title(title.centered())
      .title_bottom(instructions.centered())
      .border_set(border::THICK);

    let counter_text = Text::from(vec![Line::from(vec![
      "Value: ".into(),
      self.counter.to_string().yellow(),
    ])]);

    Paragraph::new(counter_text)
      .centered()
      .block(block)
      .render(area, buf);
  }
}