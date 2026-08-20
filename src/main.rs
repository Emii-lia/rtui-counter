use crate::state::App;
use color_eyre::Result;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use crate::event::handler::EventHandler;
use crate::event::TuiEvent;
use crate::tui::Tui;
use crate::update::update;

pub mod state;
pub mod event;
pub mod tui;
pub mod ui;
pub mod update;

fn main() -> Result<()> {
  let mut app = App::new();
  let backend = CrosstermBackend::new(std::io::stderr());
  let terminal = Terminal::new(backend)?;
  let events = EventHandler::new(250);
  let mut tui = Tui::new(terminal, events);
  tui.enter()?;

  while !app.exit {
    tui.draw(&mut app)?;
    match tui.events.next()? {
      TuiEvent::Tick => {}
      TuiEvent::Key(key) => update(&mut app, key),
      TuiEvent::Mouse(_) => {}
      TuiEvent::Resize(_, _) => {}
    };
  }

  tui.exit()?;
  Ok(())
}
