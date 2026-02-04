# Retro Game Boy Arcade

A terminal-based collection of classic games with authentic Game Boy green monochrome styling, built with Rust and [Ratatui](https://ratatui.rs/).

```
 ▄▀▄ █▀▄ ▄▀▀ ▄▀▄ █▀▄ █▀▀
 █▀█ █▀▄ █   █▀█ █ █ █▀▀
 ▀ ▀ ▀ ▀ ▀▀▀ ▀ ▀ ▀▀  ▀▀▀
```

## Games Included

### Snake

The classic snake game. Eat food to grow longer, avoid hitting yourself!

- Wrap-around borders (exit one side, enter the other)
- Growing difficulty as you get longer

### Dino Run

Chrome Dinosaur-style endless runner.

- Jump over cacti
- Duck under birds (unlocks after 50 points)
- Speed increases over time

## Installation

1. Ensure you have [Rust](https://www.rust-lang.org/) installed (`rustup` recommended).
2. Clone this repository.
3. Run the arcade:

```bash
cargo run
```

## Controls

### Menu

| Key               | Action              |
| ----------------- | ------------------- |
| **W / ↑**         | Move selection up   |
| **S / ↓**         | Move selection down |
| **Enter / Space** | Start game          |
| **Q / Esc**       | Quit                |

### Snake

| Key         | Action                 |
| ----------- | ---------------------- |
| **W / ↑**   | Move up                |
| **A / ←**   | Move left              |
| **S / ↓**   | Move down              |
| **D / →**   | Move right             |
| **P**       | Pause                  |
| **R**       | Retry (when game over) |
| **M**       | Back to menu           |
| **Q / Esc** | Quit                   |

### Dino Run

| Key               | Action                 |
| ----------------- | ---------------------- |
| **Space / W / ↑** | Jump                   |
| **S / ↓**         | Duck                   |
| **P**             | Pause                  |
| **R**             | Retry (when game over) |
| **M**             | Back to menu           |
| **Q / Esc**       | Quit                   |

## Project Structure

```
src/
├── main.rs       # Entry point, terminal setup, main app loop
├── menu.rs       # Game selection menu
├── theme.rs      # Game Boy color palette & styling
└── games/
    ├── mod.rs    # Games module definition
    ├── snake.rs  # Snake game
    └── dino.rs   # Dino Run game
```

## Game Boy Theme

The arcade uses the classic Game Boy green palette:

- **Dark Green** `#0F380F` - Background
- **Medium Dark** `#306230` - Dim elements
- **Medium Light** `#8BAC0F` - Objects
- **Light Green** `#9BBC0F` - Text & highlights

## Adding New Games

See `Claude.md` for detailed instructions on how to add new games to the arcade.

## Requirements

- Terminal with true-color support (most modern terminals)
- Rust 1.70+ recommended

## Dependencies

- `ratatui` - Terminal UI framework
- `crossterm` - Cross-platform terminal handling
- `rand` - Random number generation

## Terminal Cleanup

If the game crashes or the terminal looks broken, run `reset` in your terminal to restore normal mode.
