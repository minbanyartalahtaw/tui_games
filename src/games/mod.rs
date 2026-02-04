//! Game modules for the retro arcade.

pub mod dino;
pub mod insect_train;
pub mod snake;

/// Result type for game outcomes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameResult {
    /// Player quit the game
    Quit,
    /// Player wants to return to menu
    BackToMenu,
}
