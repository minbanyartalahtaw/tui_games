//! Retro Game Boy style main menu for game selection.

use crate::theme;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io::{self, Stdout};
use std::time::Duration;

/// Available games in the arcade
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameChoice {
    Snake,
    DinoRun,
    InsectTrain,
}

impl GameChoice {
    fn name(&self) -> &str {
        match self {
            GameChoice::Snake => "SNAKE",
            GameChoice::DinoRun => "DINO RUN",
            GameChoice::InsectTrain => "INSECT TRAIN",
        }
    }

    fn description(&self) -> &str {
        match self {
            GameChoice::Snake => "Classic snake game. Eat food, grow longer!",
            GameChoice::DinoRun => "Endless runner. Jump over obstacles!",
            GameChoice::InsectTrain => "2-Player battle! Eat numbers, grow & block!",
        }
    }
}

const GAMES: [GameChoice; 3] = [GameChoice::Snake, GameChoice::DinoRun, GameChoice::InsectTrain];

/// Menu result
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuResult {
    /// User selected a game
    Selected(GameChoice),
    /// User wants to quit
    Quit,
}

struct MenuState {
    selected: usize,
}

impl MenuState {
    fn new() -> Self {
        Self { selected: 0 }
    }

    fn next(&mut self) {
        self.selected = (self.selected + 1) % GAMES.len();
    }

    fn prev(&mut self) {
        self.selected = if self.selected == 0 {
            GAMES.len() - 1
        } else {
            self.selected - 1
        };
    }

    fn current(&self) -> GameChoice {
        GAMES[self.selected]
    }
}

fn draw_menu(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    state: &MenuState,
) -> io::Result<()> {
    terminal.draw(|frame| {
        let area = frame.area();

        // Fill background
        let bg_block = Block::default().style(theme::bg_style());
        frame.render_widget(bg_block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Length(7),
                Constraint::Min(10),
                Constraint::Length(3),
                Constraint::Length(1),
            ])
            .split(area);

        // Title banner
        let banner = vec![
            Line::from(""),
            Line::from(Span::styled(
                "▄▀▄ █▀▄ ▄▀▀ ▄▀▄ █▀▄ █▀▀",
                theme::title_style(),
            )),
            Line::from(Span::styled(
                "█▀█ █▀▄ █   █▀█ █ █ █▀▀",
                theme::title_style(),
            )),
            Line::from(Span::styled(
                "▀ ▀ ▀ ▀ ▀▀▀ ▀ ▀ ▀▀  ▀▀▀",
                theme::title_style(),
            )),
            Line::from(""),
            Line::from(Span::styled("RETRO GAME BOY", theme::dim_style())),
            Line::from(""),
        ];
        let banner_paragraph = Paragraph::new(banner).alignment(Alignment::Center);
        frame.render_widget(banner_paragraph, chunks[1]);

        // Game selection area
        let menu_width = 36;
        let menu_height = (GAMES.len() * 2 + 4) as u16;
        let menu_x = chunks[2].x + chunks[2].width.saturating_sub(menu_width) / 2;
        let menu_y = chunks[2].y + chunks[2].height.saturating_sub(menu_height) / 2;
        let menu_rect = Rect::new(menu_x, menu_y, menu_width, menu_height);

        let menu_block = Block::default()
            .title(" SELECT GAME ")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_style(theme::border_style())
            .style(theme::bg_style());
        frame.render_widget(menu_block, menu_rect);

        // Menu items
        let inner_menu = Rect::new(
            menu_rect.x + 2,
            menu_rect.y + 2,
            menu_rect.width - 4,
            menu_rect.height - 4,
        );

        let mut lines = Vec::new();
        for (i, game) in GAMES.iter().enumerate() {
            let style = if i == state.selected {
                theme::highlight_style()
            } else {
                theme::text_style()
            };

            let prefix = if i == state.selected { "> " } else { "  " };
            let suffix = if i == state.selected { " <" } else { "  " };

            lines.push(Line::from(Span::styled(
                format!("{}{}{}", prefix, game.name(), suffix),
                style,
            )));
            lines.push(Line::from(""));
        }

        let menu_items = Paragraph::new(lines).alignment(Alignment::Center);
        frame.render_widget(menu_items, inner_menu);

        // Description box
        let current_game = state.current();
        let desc_block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme::border_style())
            .style(theme::bg_style());
        let desc_text = Paragraph::new(Line::from(Span::styled(
            current_game.description(),
            theme::dim_style(),
        )))
        .alignment(Alignment::Center)
        .block(desc_block);
        frame.render_widget(desc_text, chunks[3]);

        // Footer controls
        let hint = Paragraph::new("[W/S] SELECT  [ENTER] PLAY  [Q] QUIT")
            .alignment(Alignment::Center)
            .style(theme::dim_style());
        frame.render_widget(hint, chunks[4]);
    })?;
    Ok(())
}

/// Run the main menu. Returns the selected game or Quit.
pub fn run(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<MenuResult> {
    let mut state = MenuState::new();

    loop {
        draw_menu(terminal, &state)?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                        return Ok(MenuResult::Quit)
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        return Ok(MenuResult::Selected(state.current()))
                    }
                    KeyCode::Char('w') | KeyCode::Char('W') | KeyCode::Up => state.prev(),
                    KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Down => state.next(),
                    _ => {}
                }
            }
        }
    }
}
