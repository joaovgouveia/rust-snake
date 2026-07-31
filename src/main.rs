use crossterm::terminal::{
    self,
    enable_raw_mode, disable_raw_mode,
    EnterAlternateScreen, LeaveAlternateScreen,
    Clear, ClearType,
};
use crossterm::{execute, queue};
use crossterm::cursor;
use crossterm::event::{self, Event, KeyCode};
use crossterm::style::Print;
use std::io::{stdout, Stdout, Write};
use std::time::{Duration, Instant};

use snake::{State, GameStatus, Direction, Position, next_state, initial_state};
mod snake;

fn render(out: &mut Stdout, state: &State) -> std::io::Result<()> {
    queue!(out, terminal::Clear(terminal::ClearType::All))?;

    for segment in &state.snake.body {
        queue!(out, cursor::MoveTo(segment.x as u16, segment.y as u16), Print("#"))?;
    }

    queue!(out, cursor::MoveTo(state.fruit.x as u16, state.fruit.y as u16), Print("O"))?;

    out.flush()
}

fn setup_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);
        original_hook(panic_info);
    }));
}

fn main() -> std::io::Result<()> {
    setup_panic_hook();
    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;

    let (cols, rows) = terminal::size()?;
    let limit = Position { 
        x: (cols as i32) - 2, 
        y: (rows as i32) - 3,
    };
    

    let mut state = initial_state(limit, 12345);
    let mut states: Vec<State> = vec![];

    let mut tick_rate = Duration::from_millis(200);
    let mut last_tick = Instant::now();

    loop {
        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        let mut input_dir: Option<Direction> = None;

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                input_dir = match key.code {
                    KeyCode::Char('w') => Some(Direction::Up), 
                    KeyCode::Char('s') => Some(Direction::Down), 
                    KeyCode::Char('a') => Some(Direction::Left), 
                    KeyCode::Char('d') => Some(Direction::Right),
                    KeyCode::Char('q') => break,
                    _ => None
                };
            }
        }

        if last_tick.elapsed() >= tick_rate {
            states.push(state.clone());
            state = next_state(&state, input_dir.as_ref());
            render(&mut out, &state)?;
            last_tick = Instant::now();

            if state.status == GameStatus::Over {
                break;
            }
        }
    }

    execute!(out, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}
