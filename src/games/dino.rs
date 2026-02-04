//! Chrome Dinosaur-style endless runner with retro Game Boy styling.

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

/// Game dimensions
const GROUND_Y: u16 = 12;
const GAME_WIDTH: u16 = 50;
const GAME_HEIGHT: u16 = 15;

/// Physics constants
const GRAVITY: f32 = 0.8;
const JUMP_VELOCITY: f32 = -3.5;
const OBSTACLE_SPEED: f32 = 1.0;

/// Tick rate (ms)
const TICK_RATE_MS: u64 = 50;

#[derive(Clone, Copy, PartialEq)]
enum ObstacleType {
    Cactus,    // Ground obstacle (jump over)
    Bird,      // Flying obstacle (duck under)
}

struct Obstacle {
    x: f32,
    y: u16,
    height: u16,
    kind: ObstacleType,
}

impl Obstacle {
    fn cactus(x: f32) -> Self {
        Self {
            x,
            y: GROUND_Y - 2,
            height: 2,
            kind: ObstacleType::Cactus,
        }
    }

    fn bird(x: f32) -> Self {
        Self {
            x,
            y: GROUND_Y - 4,
            height: 1,
            kind: ObstacleType::Bird,
        }
    }

    fn symbol(&self) -> &str {
        match self.kind {
            ObstacleType::Cactus => "▲",
            ObstacleType::Bird => "►",
        }
    }
}

struct DinoState {
    // Player position
    dino_y: f32,
    velocity_y: f32,
    is_jumping: bool,
    is_ducking: bool,

    // Obstacles
    obstacles: Vec<Obstacle>,
    spawn_timer: u32,
    spawn_interval: u32,

    // Game state
    score: u32,
    high_score: u32,
    speed_multiplier: f32,
    game_over: bool,
    paused: bool,
}

impl DinoState {
    fn new() -> Self {
        Self {
            dino_y: GROUND_Y as f32,
            velocity_y: 0.0,
            is_jumping: false,
            is_ducking: false,
            obstacles: Vec::new(),
            spawn_timer: 0,
            spawn_interval: 40,
            score: 0,
            high_score: 0,
            speed_multiplier: 1.0,
            game_over: false,
            paused: false,
        }
    }

    fn reset(&mut self) {
        self.dino_y = GROUND_Y as f32;
        self.velocity_y = 0.0;
        self.is_jumping = false;
        self.is_ducking = false;
        self.obstacles.clear();
        self.spawn_timer = 0;
        self.spawn_interval = 40;
        self.score = 0;
        self.speed_multiplier = 1.0;
        self.game_over = false;
        self.paused = false;
    }

    fn jump(&mut self) {
        if !self.is_jumping && !self.game_over {
            self.velocity_y = JUMP_VELOCITY;
            self.is_jumping = true;
            self.is_ducking = false;
        }
    }

    fn duck(&mut self, ducking: bool) {
        if !self.is_jumping {
            self.is_ducking = ducking;
        }
    }

    fn tick(&mut self) {
        if self.game_over || self.paused {
            return;
        }

        // Apply gravity
        if self.is_jumping {
            self.velocity_y += GRAVITY;
            self.dino_y += self.velocity_y;

            if self.dino_y >= GROUND_Y as f32 {
                self.dino_y = GROUND_Y as f32;
                self.is_jumping = false;
                self.velocity_y = 0.0;
            }
        }

        // Move obstacles
        let speed = OBSTACLE_SPEED * self.speed_multiplier;
        for obs in &mut self.obstacles {
            obs.x -= speed;
        }

        // Remove off-screen obstacles
        self.obstacles.retain(|obs| obs.x > -5.0);

        // Spawn new obstacles
        self.spawn_timer += 1;
        if self.spawn_timer >= self.spawn_interval {
            self.spawn_timer = 0;
            let mut rng = rand::thread_rng();

            // Randomize spawn interval
            self.spawn_interval = rng.gen_range(30..60);

            // Spawn obstacle
            let spawn_x = GAME_WIDTH as f32 + 5.0;
            let obstacle = if rng.gen_bool(0.3) && self.score > 50 {
                Obstacle::bird(spawn_x)
            } else {
                Obstacle::cactus(spawn_x)
            };
            self.obstacles.push(obstacle);
        }

        // Check collisions
        let dino_y = self.dino_y as u16;
        let dino_height = if self.is_ducking { 1 } else { 2 };
        let dino_top = dino_y.saturating_sub(dino_height - 1);

        for obs in &self.obstacles {
            let obs_x = obs.x as i32;
            // Dino is at x=5
            if obs_x >= 3 && obs_x <= 7 {
                let obs_top = obs.y;
                let obs_bottom = obs.y + obs.height - 1;

                // Check vertical overlap
                if dino_top <= obs_bottom && dino_y >= obs_top {
                    self.game_over = true;
                    if self.score > self.high_score {
                        self.high_score = self.score;
                    }
                    return;
                }
            }
        }

        // Increase score
        self.score += 1;

        // Speed up over time
        if self.score % 100 == 0 {
            self.speed_multiplier += 0.1;
        }
    }
}

fn draw_dino_ui(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    state: &DinoState,
) -> io::Result<()> {
    terminal.draw(|frame| {
        let area = frame.area();

        // Fill background
        let bg_block = Block::default().style(theme::bg_style());
        frame.render_widget(bg_block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Min(GAME_HEIGHT + 2),
                Constraint::Length(1),
            ])
            .split(area);

        // Title
        let title = Paragraph::new("< D I N O  R U N >")
            .alignment(Alignment::Center)
            .style(theme::title_style());
        frame.render_widget(title, chunks[0]);

        // Score bar
        let score_text = Line::from(vec![
            Span::styled("SCORE:", theme::dim_style()),
            Span::styled(
                format!(" {:05} ", state.score),
                theme::text_style().add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled("HIGH:", theme::dim_style()),
            Span::styled(
                format!(" {:05}", state.high_score),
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

        // Game area
        let game_outer_width = GAME_WIDTH + 2;
        let game_outer_height = GAME_HEIGHT + 2;
        let inner = chunks[2];
        let game_x = inner.x + inner.width.saturating_sub(game_outer_width) / 2;
        let game_y = inner.y + inner.height.saturating_sub(game_outer_height) / 2;
        let game_rect = Rect {
            x: game_x,
            y: game_y,
            width: game_outer_width,
            height: game_outer_height,
        };

        let game_block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme::border_style())
            .style(theme::bg_style());
        frame.render_widget(game_block, game_rect);

        let inner_game = Rect {
            x: game_rect.x + 1,
            y: game_rect.y + 1,
            width: game_rect.width - 2,
            height: game_rect.height - 2,
        };

        let buf = frame.buffer_mut();

        // Fill game area background
        for y in inner_game.y..inner_game.y + inner_game.height {
            for x in inner_game.x..inner_game.x + inner_game.width {
                buf[(x, y)].set_style(theme::bg_style());
            }
        }

        // Draw ground
        let ground_screen_y = inner_game.y + GROUND_Y + 1;
        if ground_screen_y < inner_game.y + inner_game.height {
            for x in inner_game.x..inner_game.x + inner_game.width {
                buf[(x, ground_screen_y)].set_symbol("─");
                buf[(x, ground_screen_y)].set_style(theme::object_style());
            }
        }

        // Draw dinosaur
        let dino_screen_x = inner_game.x + 5;
        let dino_screen_y = inner_game.y + state.dino_y as u16;

        if state.is_ducking {
            // Ducking dino (smaller)
            buf[(dino_screen_x, dino_screen_y)].set_symbol("▬");
            buf[(dino_screen_x, dino_screen_y)].set_style(theme::accent_style());
        } else {
            // Standing/jumping dino
            if dino_screen_y > inner_game.y {
                buf[(dino_screen_x, dino_screen_y - 1)].set_symbol("◆");
                buf[(dino_screen_x, dino_screen_y - 1)].set_style(theme::accent_style());
            }
            buf[(dino_screen_x, dino_screen_y)].set_symbol("█");
            buf[(dino_screen_x, dino_screen_y)].set_style(theme::accent_style());
        }

        // Draw obstacles
        for obs in &state.obstacles {
            let obs_x = obs.x as i32;
            if obs_x >= 0 && obs_x < GAME_WIDTH as i32 {
                let screen_x = inner_game.x + obs_x as u16;
                for h in 0..obs.height {
                    let screen_y = inner_game.y + obs.y + h;
                    if screen_x < inner_game.x + inner_game.width
                        && screen_y < inner_game.y + inner_game.height
                    {
                        buf[(screen_x, screen_y)].set_symbol(obs.symbol());
                        buf[(screen_x, screen_y)].set_style(theme::object_style());
                    }
                }
            }
        }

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
        let hint = Paragraph::new("[SPACE/W] JUMP  [S] DUCK  [P] PAUSE  [M] MENU")
            .alignment(Alignment::Center)
            .style(theme::dim_style());
        frame.render_widget(hint, chunks[3]);
    })?;
    Ok(())
}

/// Run the Dino Run game. Returns GameResult indicating how the game ended.
pub fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<GameResult> {
    let mut state = DinoState::new();
    let tick_duration = Duration::from_millis(TICK_RATE_MS);
    let mut last_tick = Instant::now();

    loop {
        let timeout = tick_duration.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    // Stop ducking on key release
                    if matches!(key.code, KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Down) {
                        state.duck(false);
                    }
                    continue;
                }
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
                    KeyCode::Char(' ') | KeyCode::Char('w') | KeyCode::Char('W') | KeyCode::Up => {
                        state.jump();
                    }
                    KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Down => {
                        state.duck(true);
                    }
                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= tick_duration {
            state.tick();
            last_tick = Instant::now();
        }

        draw_dino_ui(terminal, &state)?;
    }
}
