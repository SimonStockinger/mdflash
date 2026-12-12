use std::env;
use std::path::Path;

use color_eyre::eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

use mdflash::app::App;
use mdflash::cli::{Command, USAGE, parse_args};
use mdflash::last_deck;
use mdflash::rendering::views::render;
use mdflash::theme::Theme;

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

    let state_file = last_deck::default_file();
    let mut app = match options.path {
        Some(path) => App::open(&path, options.shuffle)?,
        None => open_last_deck(state_file.as_deref(), options.shuffle)?,
    };
    let theme = Theme::new(options.color, options.transparent);

    let terminal = ratatui::init();
    let res = run(terminal, &mut app, &theme);
    ratatui::restore();

    if let (Some(file), Some(deck)) = (&state_file, &app.last_opened) {
        last_deck::save(file, deck);
    }
    res
}

/// Continues with the last opened deck, or opens the current directory if there is none.
fn open_last_deck(state_file: Option<&Path>, shuffle: bool) -> Result<App> {
    state_file
        .and_then(last_deck::load)
        .and_then(|deck| App::resume(&deck, shuffle).ok())
        .map_or_else(|| App::open(Path::new("."), shuffle), Ok)
}

// UI & Event Loop
fn run(mut terminal: DefaultTerminal, app: &mut App, theme: &Theme) -> Result<()> {
    while !app.should_quit {
        terminal.draw(|f| render(f, app, theme))?;

        if let Event::Key(key) = event::read()? {
            app.handle_key(key);
        }
    }
    Ok(())
}
