use std::path::PathBuf;

use mdflash::cli::{Command, Options, parse_args};

fn run(path: &str, shuffle: bool) -> Command {
    Command::Run(Options {
        path: PathBuf::from(path),
        shuffle,
    })
}

#[test]
fn defaults_to_current_directory() {
    assert_eq!(parse_args(Vec::<String>::new()), Ok(run(".", false)));
}

#[test]
fn path_only() {
    assert_eq!(parse_args(["decks/"]), Ok(run("decks/", false)));
}

#[test]
fn shuffle_flags_in_any_position() {
    assert_eq!(parse_args(["-s"]), Ok(run(".", true)));
    assert_eq!(
        parse_args(["--shuffle", "deck.md"]),
        Ok(run("deck.md", true))
    );
    assert_eq!(parse_args(["deck.md", "-s"]), Ok(run("deck.md", true)));
}

#[test]
fn help() {
    assert_eq!(parse_args(["-h"]), Ok(Command::Help));
    assert_eq!(parse_args(["deck.md", "--help"]), Ok(Command::Help));
}

#[test]
fn double_dash_allows_paths_starting_with_dash() {
    assert_eq!(parse_args(["--", "-weird.md"]), Ok(run("-weird.md", false)));
}

#[test]
fn errors() {
    assert!(
        parse_args(["--nope"])
            .unwrap_err()
            .starts_with("Unknown option: --nope")
    );
    assert!(
        parse_args(["a.md", "b.md"])
            .unwrap_err()
            .starts_with("Unexpected argument: b.md")
    );
}
