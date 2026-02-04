//! Classic Snake game with retro Game Boy styling.

use crate::games::GameResult;
use crate::theme;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use rand::Rng;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io::{self, Stdout};
use std::time::{Duration, Instant};

/// Board dimensions (game grid).
const BOARD_WIDTH: u16 = 30;
const BOARD_HEIGHT: u16 = 15;
/// Tick interval for game updates (ms).
const TICK_RATE_MS: u64 = 120;

#[derive(Clone, Copy, PartialEq)]
enum SnakeDirection {
    Up,
    Down,
    Left,
    Right,
}

impl SnakeDirection {
    fn is_opposite(self, other: SnakeDirection) -> bool {
        matches!(
            (self, other),
            (SnakeDirection::Up, SnakeDirection::Down)
                | (SnakeDirection::Down, SnakeDirection::Up)
                | (SnakeDirection::Left, SnakeDirection::Right)
                | (SnakeDirection::Right, SnakeDirection::Left)
        )
    }
}

struct SnakeState {
    snake: Vec<(u16, u16)>,
    food: (u16, u16),
    direction: SnakeDirection,
    score: u32,
    high_score: u32,
    game_over: bool,
    paused: bool,
}

impl SnakeState {
    fn new() -> Self {
        let mut state = Self {
            snake: vec![(BOARD_WIDTH / 2, BOARD_HEIGHT / 2)],
            food: (0, 0),
            direction: SnakeDirection::Right,
            score: 0,
            high_score: 0,
            game_over: false,
            paused: false,
        };
        state.spawn_food();
        state
    }

    fn reset(&mut self) {
        self.snake = vec![(BOARD_WIDTH / 2, BOARD_HEIGHT / 2)];
        self.direction = SnakeDirection::Right;
        self.score = 0;
        self.game_over = false;
        self.paused = false;
        self.spawn_food();
    }

    fn head(&self) -> (u16, u16) {
        self.snake[0]
    }

    fn spawn_food(&mut self) {
        let mut rng = rand::thread_rng();
        loop {
            let x = rng.gen_range(0..BOARD_WIDTH);
            let y = rng.gen_range(0..BOARD_HEIGHT);
            let pos = (x, y);
            if !self.snake.contains(&pos) {
                self.food = pos;
                return;
            }
        }
    }

    fn set_direction(&mut self, new_dir: SnakeDirection) {
        if !new_dir.is_opposite(self.direction) {
            self.direction = new_dir;
        }
    }

    fn tick(&mut self) {
        if self.game_over || self.paused {
            return;
        }

        let (hx, hy) = self.head();
        let (nx, ny) = match self.direction {
            SnakeDirection::Up => (hx as i32, hy as i32 - 1),
            SnakeDirection::Down => (hx as i32, hy as i32 + 1),
            SnakeDirection::Left => (hx as i32 - 1, hy as i32),
            SnakeDirection::Right => (hx as i32 + 1, hy as i32),
        };
        // Wrap around borders
        let next = (
            nx.rem_euclid(BOARD_WIDTH as i32) as u16,
            ny.rem_euclid(BOARD_HEIGHT as i32) as u16,
        );

        // Self collision
        if self.snake.contains(&next) {
            self.game_over = true;
            return;
        }

        self.snake.insert(0, next);

        if next == self.food {
            self.score += 1;
            if self.score > self.high_score {
                self.high_score = self.score;
            }
            self.spawn_food();
        } else {
            self.snake.pop();
        }
    }
}

fn draw_snake_ui(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    state: &SnakeState,
) -> io::Result<()> {
    terminal.draw(|frame| {
        let area = frame.area();

        // Fill background with Game Boy dark green
        let bg_block = Block::default().style(theme::bg_style());
        frame.render_widget(bg_block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Min(BOARD_HEIGHT + 2),
                Constraint::Length(1),
            ])
            .split(area);

        // Title
        let title = Paragraph::new("< S N A K E >")
            .alignment(Alignment::Center)
            .style(theme::title_style());
        frame.render_widget(title, chunks[0]);

        // Score bar
        let score_text = Line::from(vec![
            Span::styled("SCORE:", theme::dim_style()),
            Span::styled(
                format!(" {:04} ", state.score),
                theme::text_style().add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled("HIGH:", theme::dim_style()),
            Span::styled(
                format!(" {:04}", state.high_score),
                theme::accent_style(),
            ),
        ]);
        let score_block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme::border_style())
            .style(theme::bg_style());
        let score_paragraph = Paragraph::new(score_text)
            .alignment(Alignment::Center)
            .block(score_block);
        frame.render_widget(score_paragraph, chunks[1]);

        // Game board
        let board_outer_width = BOARD_WIDTH + 2;
        let board_outer_height = BOARD_HEIGHT + 2;
        let inner = chunks[2];
        let board_x = inner.x + inner.width.saturating_sub(board_outer_width) / 2;
        let board_y = inner.y + inner.height.saturating_sub(board_outer_height) / 2;
        let board_rect = Rect {
            x: board_x,
            y: board_y,
            width: board_outer_width,
            height: board_outer_height,
        };

        let board_block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme::border_style())
            .style(theme::bg_style());
        frame.render_widget(board_block, board_rect);

        let inner_board = Rect {
            x: board_rect.x + 1,
            y: board_rect.y + 1,
            width: board_rect.width - 2,
            height: board_rect.height - 2,
        };

        // Fill inner board background
        let buf = frame.buffer_mut();
        for y in inner_board.y..inner_board.y + inner_board.height {
            for x in inner_board.x..inner_board.x + inner_board.width {
                buf[(x, y)].set_style(theme::bg_style());
            }
        }

        // Draw snake
        for (i, &(sx, sy)) in state.snake.iter().enumerate() {
            let style = if i == 0 {
                theme::object_style()
            } else {
                theme::dim_style()
            };
            let x = inner_board.x + sx;
            let y = inner_board.y + sy;
            buf[(x, y)].set_symbol("█");
            buf[(x, y)].set_style(style);
        }

        // Draw food
        let (fx, fy) = state.food;
        let x = inner_board.x + fx;
        let y = inner_board.y + fy;
        buf[(x, y)].set_symbol("●");
        buf[(x, y)].set_style(theme::accent_style());

        // Game over / paused overlay
        if state.game_over {
            let popup = Paragraph::new(vec![
                Line::from(Span::styled("GAME OVER", theme::highlight_style())),
                Line::from(""),
                Line::from(Span::styled("[R] RETRY  [M] MENU", theme::dim_style())),
            ])
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme::border_style())
                    .style(theme::bg_style()),
            );
            let pw = 26;
            let ph = 5;
            let px = inner.x + inner.width.saturating_sub(pw) / 2;
            let py = inner.y + inner.height.saturating_sub(ph) / 2;
            frame.render_widget(popup, Rect::new(px, py, pw, ph));
        } else if state.paused {
            let popup = Paragraph::new(vec![
                Line::from(Span::styled("PAUSED", theme::highlight_style())),
                Line::from(""),
                Line::from(Span::styled("[P] RESUME  [M] MENU", theme::dim_style())),
            ])
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme::border_style())
                    .style(theme::bg_style()),
            );
            let pw = 26;
            let ph = 5;
            let px = inner.x + inner.width.saturating_sub(pw) / 2;
            let py = inner.y + inner.height.saturating_sub(ph) / 2;
            frame.render_widget(popup, Rect::new(px, py, pw, ph));
        }

        // Footer hint
        let hint = Paragraph::new("[W/A/S/D] MOVE  [P] PAUSE  [M] MENU")
            .alignment(Alignment::Center)
            .style(theme::dim_style());
        frame.render_widget(hint, chunks[3]);
    })?;
    Ok(())
}

/// Run the Snake game. Returns GameResult indicating how the game ended.
pub fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<GameResult> {
    let mut state = SnakeState::new();
    let tick_duration = Duration::from_millis(TICK_RATE_MS);
    let mut last_tick = Instant::now();

    loop {
        let timeout = tick_duration.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                        return Ok(GameResult::Quit)
                    }
                    KeyCode::Char('m') | KeyCode::Char('M') => {
                        return Ok(GameResult::BackToMenu)
                    }
                    KeyCode::Char('r') | KeyCode::Char('R') if state.game_over => {
                        state.reset();
                    }
                    KeyCode::Char('p') | KeyCode::Char('P') => {
                        state.paused = !state.paused;
                    }
                    KeyCode::Char('w') | KeyCode::Char('W') | KeyCode::Up => {
                        state.set_direction(SnakeDirection::Up)
                    }
                    KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Down => {
                        state.set_direction(SnakeDirection::Down)
                    }
                    KeyCode::Char('a') | KeyCode::Char('A') | KeyCode::Left => {
                        state.set_direction(SnakeDirection::Left)
                    }
                    KeyCode::Char('d') | KeyCode::Char('D') | KeyCode::Right => {
                        state.set_direction(SnakeDirection::Right)
                    }
                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= tick_duration {
            state.tick();
            last_tick = Instant::now();
        }

        draw_snake_ui(terminal, &state)?;
    }
}
