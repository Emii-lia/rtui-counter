pub mod handler;

use crossterm::event::{KeyEvent, MouseEvent};

#[derive(Clone, Copy, Debug)]
pub enum TuiEvent {
  Tick,
  Key(KeyEvent),
  Mouse(MouseEvent),
  Resize(u16, u16),
}