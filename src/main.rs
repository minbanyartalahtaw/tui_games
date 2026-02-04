//! Retro Game Boy Arcade - A collection of classic games with retro styling.
//!
//! This is the main entry point that displays the game selection menu
//! and launches the chosen game.

mod games;
mod menu;
mod theme;

use crossterm::{
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, is_raw_mode_enabled, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use games::GameResult;
use menu::{GameChoice, MenuResult};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, Stdout};

/// Restore terminal to normal mode. Used on normal exit and in panic hook.
fn restore_terminal() -> io::Result<()> {
    if is_raw_mode_enabled()? {
        disable_raw_mode()?;
        execute!(io::stdout(), LeaveAlternateScreen)?;
    }
    Ok(())
}

fn setup_terminal() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    Terminal::new(CrosstermBackend::new(io::stdout()))
}

fn teardown_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    restore_terminal()?;
    terminal.show_cursor()?;
    Ok(())
}

fn main() -> io::Result<()> {
    // Set up panic hook to restore terminal on crash
    let default_panic = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        default_panic(info);
    }));

    let mut terminal = setup_terminal()?;

    // Main application loop
    loop {
        // Show menu and get selection
        match menu::run(&mut terminal)? {
            MenuResult::Quit => break,
            MenuResult::Selected(game) => {
                // Run the selected game
                let result = match game {
                    GameChoice::Snake => games::snake::run(&mut terminal)?,
                    GameChoice::DinoRun => games::dino::run(&mut terminal)?,
                    GameChoice::InsectTrain => games::insect_train::run(&mut terminal)?,
                };

                // Handle game result
                match result {
                    GameResult::Quit => break,
                    GameResult::BackToMenu => continue,
                }
            }
        }
    }

    teardown_terminal(&mut terminal)?;
    Ok(())
}
