//! Retro Game Boy color theme and styling utilities.

use ratatui::style::{Color, Modifier, Style};

/// Classic Game Boy green palette (dark to light)
pub mod gameboy {
    use super::*;

    pub const DARK: Color = Color::Rgb(24, 32, 24);
    /// Dark green
    pub const MID_DARK: Color = Color::Rgb(80, 160, 80);
    /// Light green
    pub const MID_LIGHT: Color = Color::Rgb(224, 240, 224);
    /// Lightest green (foreground/text)
    pub const LIGHT: Color = Color::Rgb(120, 135, 120);

}

/// Get the default background style
pub fn bg_style() -> Style {
    Style::default().bg(gameboy::DARK)
}

/// Get style for primary text/foreground
pub fn text_style() -> Style {
    Style::default().fg(gameboy::LIGHT).bg(gameboy::DARK)
}

/// Get style for secondary/dimmed text
pub fn dim_style() -> Style {
    Style::default().fg(gameboy::MID_DARK).bg(gameboy::DARK)
}

/// Get style for highlighted/selected items
pub fn highlight_style() -> Style {
    Style::default()
        .fg(gameboy::DARK)
        .bg(gameboy::LIGHT)
        .add_modifier(Modifier::BOLD)
}

/// Get style for borders
pub fn border_style() -> Style {
    Style::default().fg(gameboy::MID_LIGHT).bg(gameboy::DARK)
}

/// Get style for titles
pub fn title_style() -> Style {
    Style::default()
        .fg(gameboy::LIGHT)
        .bg(gameboy::DARK)
        .add_modifier(Modifier::BOLD)
}

/// Get style for game objects (snake body, obstacles)
pub fn object_style() -> Style {
    Style::default().fg(gameboy::MID_LIGHT).bg(gameboy::DARK)
}

/// Get style for special objects (snake head, player, food)
pub fn accent_style() -> Style {
    Style::default()
        .fg(gameboy::LIGHT)
        .bg(gameboy::MID_DARK)
        .add_modifier(Modifier::BOLD)
}
