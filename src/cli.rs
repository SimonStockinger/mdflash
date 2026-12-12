use std::path::PathBuf;

pub const USAGE: &str = "\
mdflash - Markdown flashcards in the terminal

Usage:
  mdflash [OPTIONS] [PATH]

Arguments:
  [PATH]  A deck file (.md) or a directory of decks [default: .]

Options:
  -s, --shuffle  Show the cards of each deck in random order
  -h, --help     Print this help";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub path: PathBuf,
    pub shuffle: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Run(Options),
    Help,
}

/// Parses the command line arguments (without the program name).
pub fn parse_args<I, S>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut path = None;
    let mut shuffle = false;
    let mut only_positional = false;

    for arg in args {
        let arg = arg.into();
        if !only_positional && arg.starts_with('-') && arg != "-" {
            match arg.as_str() {
                "-s" | "--shuffle" => shuffle = true,
                "-h" | "--help" => return Ok(Command::Help),
                "--" => only_positional = true,
                _ => return Err(format!("Unknown option: {arg}\n\n{USAGE}")),
            }
        } else if path.is_none() {
            path = Some(PathBuf::from(arg));
        } else {
            return Err(format!("Unexpected argument: {arg}\n\n{USAGE}"));
        }
    }

    Ok(Command::Run(Options {
        path: path.unwrap_or_else(|| PathBuf::from(".")),
        shuffle,
    }))
}
