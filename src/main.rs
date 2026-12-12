use std::env;
use std::path::PathBuf;

use color_eyre::eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

use mdflash::app::App;
use mdflash::rendering::views::render;

fn main() -> Result<()> {
    color_eyre::install()?;

    let arg = env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let mut app = App::open(PathBuf::from(arg))?;

    let terminal = ratatui::init();
    let res = run(terminal, &mut app);
    ratatui::restore();
    res
}

// UI & Event Loop
fn run(mut terminal: DefaultTerminal, app: &mut App) -> Result<()> {
    while !app.should_quit {
        terminal.draw(|f| render(f, app))?;

        if let Event::Key(key) = event::read()? {
            app.handle_key(key);
        }
    }
    Ok(())
}
