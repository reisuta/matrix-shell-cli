//! 画面の更新とキー操作のループ。

use std::io::{self, BufWriter, Write, stdout};
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::queue;
use crossterm::terminal::{self, Clear, ClearType};

use crate::background::{Background, Rect};
use crate::config::Config;
use crate::layout::Panel;
use crate::terminal::{TerminalGuard, draw_panel, draw_strokes};

const TICK: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Quit,
    Next,
    Previous,
}

struct App {
    config: Config,
    highlight: Option<usize>,
    background: Background,
    cols: u16,
    rows: u16,
    keep_out: Rect,
}

pub fn run(config: Config, highlight: Option<usize>, seed: Option<u64>) -> Result<()> {
    let _guard = TerminalGuard::new()?;
    let mut out = BufWriter::new(stdout());
    let (cols, rows) = terminal::size()?;

    let mut app = App {
        config,
        highlight,
        background: Background::new(seed),
        cols,
        rows,
        keep_out: Rect::default(),
    };
    app.redraw(&mut out)?;

    let mut next_tick = Instant::now() + TICK;
    loop {
        let wait = next_tick.saturating_duration_since(Instant::now());
        if event::poll(wait)? {
            match event::read()? {
                Event::Key(key) => match action_for(key) {
                    Some(Action::Quit) => return Ok(()),
                    Some(action) => {
                        app.highlight =
                            move_highlight(app.highlight, app.config.chapters.len(), action);
                        app.draw_panel(&mut out)?;
                        out.flush()?;
                    }
                    None => {}
                },
                Event::Resize(cols, rows) => {
                    (app.cols, app.rows) = (cols, rows);
                    app.redraw(&mut out)?;
                }
                _ => {}
            }
        } else {
            app.tick(&mut out)?;
            next_tick = Instant::now() + TICK;
        }
    }
}

impl App {
    fn redraw(&mut self, out: &mut impl Write) -> io::Result<()> {
        queue!(out, Clear(ClearType::All))?;
        self.draw_panel(out)?;
        let strokes = self.background.fill(self.cols, self.rows, self.keep_out);
        draw_strokes(out, &strokes)?;
        out.flush()
    }

    fn draw_panel(&mut self, out: &mut impl Write) -> io::Result<()> {
        let panel = Panel::build(
            &self.config,
            self.highlight,
            usize::from(self.cols),
            usize::from(self.rows),
        );
        self.keep_out = draw_panel(out, &panel, self.cols, self.rows)?;
        Ok(())
    }

    fn tick(&mut self, out: &mut impl Write) -> io::Result<()> {
        let strokes = self.background.tick(self.cols, self.rows, self.keep_out);
        draw_strokes(out, &strokes)?;
        out.flush()
    }
}

fn action_for(key: KeyEvent) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Action::Quit),
        KeyCode::Char('q') | KeyCode::Esc => Some(Action::Quit),
        KeyCode::Char('j') | KeyCode::Down => Some(Action::Next),
        KeyCode::Char('k') | KeyCode::Up => Some(Action::Previous),
        _ => None,
    }
}

/// 強調する章を 1 つ動かす。端まで来たら止まる。
fn move_highlight(current: Option<usize>, total: usize, action: Action) -> Option<usize> {
    let last = total.checked_sub(1)?;
    match (current, action) {
        (_, Action::Quit) => current,
        (None, _) => Some(0),
        (Some(i), Action::Next) => Some((i + 1).min(last)),
        (Some(i), Action::Previous) => Some(i.saturating_sub(1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_moves_and_stops_at_the_ends() {
        assert_eq!(move_highlight(None, 3, Action::Next), Some(0));
        assert_eq!(move_highlight(Some(0), 3, Action::Next), Some(1));
        assert_eq!(move_highlight(Some(2), 3, Action::Next), Some(2));
        assert_eq!(move_highlight(Some(0), 3, Action::Previous), Some(0));
        assert_eq!(move_highlight(None, 0, Action::Next), None);
    }

    #[test]
    fn ctrl_c_quits_but_plain_c_does_not() {
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        let c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE);
        assert_eq!(action_for(ctrl_c), Some(Action::Quit));
        assert_eq!(action_for(c), None);
    }
}
