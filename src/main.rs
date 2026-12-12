use std::env;

use color_eyre::eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

use mdflash::app::App;
use mdflash::cli::{Command, USAGE, parse_args};
use mdflash::rendering::views::render;

fn main() -> Result<()> {
    color_eyre::install()?;

    let options = match parse_args(env::args().skip(1)) {
        Ok(Command::Run(options)) => options,
        Ok(Command::Help) => {
            println!("{USAGE}");
            return Ok(());
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };

    let mut app = App::open(&options.path, options.shuffle)?;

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
