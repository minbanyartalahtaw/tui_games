//! Insect Train - A 2-player competitive snake-like game.
//!
//! Player 1 uses WASD keys, Player 2 uses IJKL keys.
//! Eat numbers to grow longer and try to block your opponent!

use crate::games::GameResult;
use crate::theme;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use rand::Rng;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io::{self, Stdout};
use std::time::{Duration, Instant};

/// Board dimensions (game grid).
const BOARD_WIDTH: u16 = 70;
const BOARD_HEIGHT: u16 = 35;
/// Tick interval for game updates (ms).
const TICK_RATE_MS: u64 = 100;
/// Maximum number value that can spawn
const MAX_NUMBER: u8 = 10;

#[derive(Clone, Copy, PartialEq)]
enum MoveDirection {
    Up,
    Down,
    Left,
    Right,
}

impl MoveDirection {
    fn is_opposite(self, other: MoveDirection) -> bool {
        matches!(
            (self, other),
            (MoveDirection::Up, MoveDirection::Down)
                | (MoveDirection::Down, MoveDirection::Up)
                | (MoveDirection::Left, MoveDirection::Right)
                | (MoveDirection::Right, MoveDirection::Left)
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum PlayerID {
    Player1,
    Player2,
}

struct Player {
    body: Vec<(u16, u16)>,
    direction: MoveDirection,
    score: u32,
    alive: bool,
}

impl Player {
    fn new(start_pos: (u16, u16), direction: MoveDirection) -> Self {
        Self {
            body: vec![start_pos],
            direction,
            score: 0,
            alive: true,
        }
    }

    fn head(&self) -> (u16, u16) {
        self.body[0]
    }

    fn set_direction(&mut self, new_dir: MoveDirection) {
        if !new_dir.is_opposite(self.direction) {
            self.direction = new_dir;
        }
    }

    fn next_position(&self) -> (u16, u16) {
        let (hx, hy) = self.head();
        let (nx, ny) = match self.direction {
            MoveDirection::Up => (hx as i32, hy as i32 - 1),
            MoveDirection::Down => (hx as i32, hy as i32 + 1),
            MoveDirection::Left => (hx as i32 - 1, hy as i32),
            MoveDirection::Right => (hx as i32 + 1, hy as i32),
        };
        // Wrap around borders
        (
            nx.rem_euclid(BOARD_WIDTH as i32) as u16,
            ny.rem_euclid(BOARD_HEIGHT as i32) as u16,
        )
    }

    fn move_to(&mut self, pos: (u16, u16), grow: bool) {
        self.body.insert(0, pos);
        if !grow {
            self.body.pop();
        }
    }
}

struct NumberItem {
    pos: (u16, u16),
    value: u8,
}

struct GameState {
    player1: Player,
    player2: Player,
    numbers: Vec<NumberItem>,
    game_over: bool,
    winner: Option<PlayerID>,
    paused: bool,
    p1_high_score: u32,
    p2_high_score: u32,
}

impl GameState {
    fn new() -> Self {
        let mut state = Self {
            player1: Player::new(
                (BOARD_WIDTH / 4, BOARD_HEIGHT / 2),
                MoveDirection::Right,
            ),
            player2: Player::new(
                (3 * BOARD_WIDTH / 4, BOARD_HEIGHT / 2),
                MoveDirection::Left,
            ),
            numbers: Vec::new(),
            game_over: false,
            winner: None,
            paused: false,
            p1_high_score: 0,
            p2_high_score: 0,
        };
        // Spawn initial numbers
        for _ in 0..3 {
            state.spawn_number();
        }
        state
    }

    fn reset(&mut self) {
        self.player1 = Player::new(
            (BOARD_WIDTH / 4, BOARD_HEIGHT / 2),
            MoveDirection::Right,
        );
        self.player2 = Player::new(
            (3 * BOARD_WIDTH / 4, BOARD_HEIGHT / 2),
            MoveDirection::Left,
        );
        self.numbers.clear();
        self.game_over = false;
        self.winner = None;
        self.paused = false;
        for _ in 0..3 {
            self.spawn_number();
        }
    }

    fn is_position_occupied(&self, pos: (u16, u16)) -> bool {
        self.player1.body.contains(&pos)
            || self.player2.body.contains(&pos)
            || self.numbers.iter().any(|n| n.pos == pos)
    }

    fn spawn_number(&mut self) {
        let mut rng = rand::thread_rng();
        for _ in 0..100 {
            // Try up to 100 times to find empty spot
            let x = rng.gen_range(0..BOARD_WIDTH);
            let y = rng.gen_range(0..BOARD_HEIGHT);
            let pos = (x, y);
            if !self.is_position_occupied(pos) {
                let value = rng.gen_range(1..=MAX_NUMBER);
                self.numbers.push(NumberItem { pos, value });
                return;
            }
        }
    }

    fn tick(&mut self) {
        if self.game_over || self.paused {
            return;
        }

        // Calculate next positions
        let p1_next = self.player1.next_position();
        let p2_next = self.player2.next_position();

        // Check head-on collision (both moving to same position)
        if p1_next == p2_next {
            // Both die on head-on collision - it's a draw
            self.player1.alive = false;
            self.player2.alive = false;
            self.game_over = true;
            self.winner = None;
            return;
        }

        // Check if P1 collides with P2's body (excluding head that's about to move)
        let p1_hits_p2 = self.player2.body.contains(&p1_next);
        // Check if P1 collides with own body
        let p1_hits_self = self.player1.body.contains(&p1_next);

        // Check if P2 collides with P1's body (excluding head that's about to move)
        let p2_hits_p1 = self.player1.body.contains(&p2_next);
        // Check if P2 collides with own body
        let p2_hits_self = self.player2.body.contains(&p2_next);

        // Determine deaths
        let p1_dies = p1_hits_p2 || p1_hits_self;
        let p2_dies = p2_hits_p1 || p2_hits_self;

        if p1_dies && p2_dies {
            self.player1.alive = false;
            self.player2.alive = false;
            self.game_over = true;
            self.winner = None;
        } else if p1_dies {
            self.player1.alive = false;
            self.game_over = true;
            self.winner = Some(PlayerID::Player2);
            // Update high scores
            if self.player2.score > self.p2_high_score {
                self.p2_high_score = self.player2.score;
            }
        } else if p2_dies {
            self.player2.alive = false;
            self.game_over = true;
            self.winner = Some(PlayerID::Player1);
            // Update high scores
            if self.player1.score > self.p1_high_score {
                self.p1_high_score = self.player1.score;
            }
        } else {
            // Both survive, move them

            // Check if P1 eats a number
            let mut p1_grow = false;
            if let Some(idx) = self.numbers.iter().position(|n| n.pos == p1_next) {
                let value = self.numbers[idx].value;
                self.player1.score += value as u32;
                // Grow by the number value
                for _ in 0..value {
                    p1_grow = true;
                }
                self.numbers.remove(idx);
                self.spawn_number();
            }

            // Check if P2 eats a number
            let mut p2_grow = false;
            if let Some(idx) = self.numbers.iter().position(|n| n.pos == p2_next) {
                let value = self.numbers[idx].value;
                self.player2.score += value as u32;
                // Grow by the number value
                for _ in 0..value {
                    p2_grow = true;
                }
                self.numbers.remove(idx);
                self.spawn_number();
            }

            self.player1.move_to(p1_next, p1_grow);
            self.player2.move_to(p2_next, p2_grow);

            // Spawn more numbers occasionally
            let mut rng = rand::thread_rng();
            if self.numbers.len() < 10 && rng.gen_bool(0.1) {
                self.spawn_number();
            }
        }
    }
}

fn draw_ui(terminal: &mut Terminal<CrosstermBackend<Stdout>>, state: &GameState) -> io::Result<()> {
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
                Constraint::Length(2),
            ])
            .split(area);

        // Title
        let title = Paragraph::new("< I N S E C T   T R A I N >")
            .alignment(Alignment::Center)
            .style(theme::title_style());
        frame.render_widget(title, chunks[0]);

        // Score bar - split for both players
        let score_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(chunks[1]);

        // Player 1 score (left side)
        let p1_style = Style::default()
            .fg(Color::Rgb(100, 200, 100))
            .add_modifier(Modifier::BOLD);
        let p1_score_text = Line::from(vec![
            Span::styled("P1 ", p1_style),
            Span::styled("SCORE:", theme::dim_style()),
            Span::styled(
                format!(" {:04} ", state.player1.score),
                theme::text_style().add_modifier(Modifier::BOLD),
            ),
            Span::styled("HIGH:", theme::dim_style()),
            Span::styled(format!(" {:04}", state.p1_high_score), theme::dim_style()),
        ]);
        let p1_score_block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme::border_style())
            .style(theme::bg_style());
        let p1_score_paragraph = Paragraph::new(p1_score_text)
            .alignment(Alignment::Center)
            .block(p1_score_block);
        frame.render_widget(p1_score_paragraph, score_chunks[0]);

        // Player 2 score (right side)
        let p2_style = Style::default()
            .fg(Color::Rgb(200, 150, 50))
            .add_modifier(Modifier::BOLD);
        let p2_score_text = Line::from(vec![
            Span::styled("P2 ", p2_style),
            Span::styled("SCORE:", theme::dim_style()),
            Span::styled(
                format!(" {:04} ", state.player2.score),
                theme::text_style().add_modifier(Modifier::BOLD),
            ),
            Span::styled("HIGH:", theme::dim_style()),
            Span::styled(format!(" {:04}", state.p2_high_score), theme::dim_style()),
        ]);
        let p2_score_block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme::border_style())
            .style(theme::bg_style());
        let p2_score_paragraph = Paragraph::new(p2_score_text)
            .alignment(Alignment::Center)
            .block(p2_score_block);
        frame.render_widget(p2_score_paragraph, score_chunks[1]);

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
            .title(" ARENA ")
            .title_alignment(Alignment::Center)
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

        // Draw numbers
        for number in &state.numbers {
            let x = inner_board.x + number.pos.0;
            let y = inner_board.y + number.pos.1;
            if x < inner_board.x + inner_board.width && y < inner_board.y + inner_board.height {
                buf[(x, y)].set_symbol(&number.value.to_string());
                buf[(x, y)].set_style(theme::highlight_style());
            }
        }

        // Draw Player 1 (green)
        let p1_head_style = Style::default()
            .fg(Color::Rgb(50, 255, 50))
            .add_modifier(Modifier::BOLD);
        let p1_body_style = Style::default().fg(Color::Rgb(100, 200, 100));

        for (i, &(sx, sy)) in state.player1.body.iter().enumerate() {
            let style = if i == 0 {
                p1_head_style
            } else {
                p1_body_style
            };
            let x = inner_board.x + sx;
            let y = inner_board.y + sy;
            if x < inner_board.x + inner_board.width && y < inner_board.y + inner_board.height {
                let symbol = if i == 0 { "█" } else { "▓" };
                buf[(x, y)].set_symbol(symbol);
                buf[(x, y)].set_style(style);
            }
        }

        // Draw Player 2 (orange/yellow)
        let p2_head_style = Style::default()
            .fg(Color::Rgb(255, 200, 50))
            .add_modifier(Modifier::BOLD);
        let p2_body_style = Style::default().fg(Color::Rgb(200, 150, 50));

        for (i, &(sx, sy)) in state.player2.body.iter().enumerate() {
            let style = if i == 0 {
                p2_head_style
            } else {
                p2_body_style
            };
            let x = inner_board.x + sx;
            let y = inner_board.y + sy;
            if x < inner_board.x + inner_board.width && y < inner_board.y + inner_board.height {
                let symbol = if i == 0 { "█" } else { "▒" };
                buf[(x, y)].set_symbol(symbol);
                buf[(x, y)].set_style(style);
            }
        }

        // Game over / paused overlay
        if state.game_over {
            let winner_text = match state.winner {
                Some(PlayerID::Player1) => "PLAYER 1 WINS!",
                Some(PlayerID::Player2) => "PLAYER 2 WINS!",
                None => "IT'S A DRAW!",
            };
            let popup = Paragraph::new(vec![
                Line::from(Span::styled("GAME OVER", theme::highlight_style())),
                Line::from(""),
                Line::from(Span::styled(winner_text, theme::dim_style())),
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
            let pw = 28;
            let ph = 7;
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

        // Footer controls - two lines for both players
        let controls = Paragraph::new(vec![
            Line::from(Span::styled(
                "P1: [W/A/S/D]  P2: [I/J/K/L]  [P] PAUSE  [M] MENU",
                theme::dim_style(),
            )),
        ])
        .alignment(Alignment::Center);
        frame.render_widget(controls, chunks[3]);
    })?;
    Ok(())
}

/// Run the Insect Train game. Returns GameResult indicating how the game ended.
pub fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<GameResult> {
    let mut state = GameState::new();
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
                    // Global controls
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                        return Ok(GameResult::Quit)
                    }
                    KeyCode::Char('m') | KeyCode::Char('M') => return Ok(GameResult::BackToMenu),
                    KeyCode::Char('r') | KeyCode::Char('R') if state.game_over => {
                        state.reset();
                    }
                    KeyCode::Char('p') | KeyCode::Char('P') => {
                        state.paused = !state.paused;
                    }

                    // Player 1 controls: WASD
                    KeyCode::Char('w') | KeyCode::Char('W') => {
                        state.player1.set_direction(MoveDirection::Up)
                    }
                    KeyCode::Char('s') | KeyCode::Char('S') => {
                        state.player1.set_direction(MoveDirection::Down)
                    }
                    KeyCode::Char('a') | KeyCode::Char('A') => {
                        state.player1.set_direction(MoveDirection::Left)
                    }
                    KeyCode::Char('d') | KeyCode::Char('D') => {
                        state.player1.set_direction(MoveDirection::Right)
                    }

                    // Player 2 controls: IJKL
                    KeyCode::Char('i') | KeyCode::Char('I') => {
                        state.player2.set_direction(MoveDirection::Up)
                    }
                    KeyCode::Char('k') | KeyCode::Char('K') => {
                        state.player2.set_direction(MoveDirection::Down)
                    }
                    KeyCode::Char('j') | KeyCode::Char('J') => {
                        state.player2.set_direction(MoveDirection::Left)
                    }
                    KeyCode::Char('l') | KeyCode::Char('L') => {
                        state.player2.set_direction(MoveDirection::Right)
                    }

                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= tick_duration {
            state.tick();
            last_tick = Instant::now();
        }

        draw_ui(terminal, &state)?;
    }
}
