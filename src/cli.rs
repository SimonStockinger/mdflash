use std::path::PathBuf;

pub const USAGE: &str = "\
mdflash - Markdown flashcards in the terminal

Usage:
  mdflash [OPTIONS] [PATH]

Arguments:
  [PATH]  A deck file (.md) or a directory of decks
          [default: the last opened deck, or . if there is none]

Options:
  -s, --shuffle      Show the cards of each deck in random order
  -c, --color        Use colors (default: plain text styles only)
  -t, --transparent  Keep the terminal's background (default: dark grey)
  -h, --help         Print this help

Short options can be combined, e.g. -sct";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `None` when no path was given: continue with the last opened deck
    pub path: Option<PathBuf>,
    pub shuffle: bool,
    pub color: bool,
    pub transparent: bool,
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
    let mut color = false;
    let mut transparent = false;
    let mut only_positional = false;

    for arg in args {
        let arg = arg.into();
        let is_option = !only_positional && arg.starts_with('-') && arg != "-";

        if !is_option {
            if path.is_some() {
                return Err(format!("Unexpected argument: {arg}\n\n{USAGE}"));
            }
            path = Some(PathBuf::from(arg));
            continue;
        }

        let flags: Vec<String> = if arg.starts_with("--") {
            vec![arg.clone()]
        } else {
            // Expand combined short options: -sc -> -s -c
            arg.chars().skip(1).map(|c| format!("-{c}")).collect()
        };

        for flag in flags {
            match flag.as_str() {
                "-s" | "--shuffle" => shuffle = true,
                "-c" | "--color" => color = true,
                "-t" | "--transparent" => transparent = true,
                "-h" | "--help" => return Ok(Command::Help),
                "--" => only_positional = true,
                _ => return Err(format!("Unknown option: {flag}\n\n{USAGE}")),
            }
        }
    }

    Ok(Command::Run(Options {
        path,
        shuffle,
        color,
        transparent,
    }))
}
