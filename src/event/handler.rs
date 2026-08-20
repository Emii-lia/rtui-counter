use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use crossterm::event;
use crossterm::event::Event;
use crate::event::TuiEvent;
use color_eyre::Result;

#[derive(Debug)]
pub struct EventHandler {
  #[allow(dead_code)]
  sender: mpsc::Sender<TuiEvent>,
  receiver: mpsc::Receiver<TuiEvent>,
  #[allow(dead_code)]
  handler: thread::JoinHandle<()>,
}

impl EventHandler {
  pub fn new(tick_rate: u64) -> Self {
    let tick_rate = Duration::from_millis(tick_rate);
    let (sender, receiver) = mpsc::channel();

    let handler = {
      let sender = sender.clone();
      thread::spawn(move || {
        let mut last_tick = Instant::now();
        loop {
          let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(tick_rate);

          if event::poll(timeout).expect("unable to poll events") {
            match event::read().expect("unable to read event") {
              Event::Key(key) => {
                if key.kind == event::KeyEventKind::Press {
                  sender.send(TuiEvent::Key(key))
                } else {
                  Ok(())
                }
              }
              Event::Mouse(mouse) => sender.send(TuiEvent::Mouse(mouse)),
              Event::Resize(w, h) => sender.send(TuiEvent::Resize(w, h)),
              _ => unimplemented!()
            }.expect("unable to send event");
          }

          if last_tick.elapsed() >= tick_rate {
            sender.send(TuiEvent::Tick).expect("unable to send tick event");
            last_tick = Instant::now();
          }
        }
      })
    };

    Self {
      sender,
      receiver,
      handler,
    }
  }

  pub fn next(&self) -> Result<TuiEvent> {
    Ok(self.receiver.recv()?)
  }
}