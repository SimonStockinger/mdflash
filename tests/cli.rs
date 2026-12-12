use std::path::PathBuf;

use mdflash::cli::{Command, Options, parse_args};

/// `path` is the given path argument; `""` means no path was given.
fn run(path: &str, shuffle: bool) -> Command {
    run_with(path, shuffle, false)
}

fn run_with(path: &str, shuffle: bool, color: bool) -> Command {
    run_full(path, shuffle, color, false)
}

fn run_full(path: &str, shuffle: bool, color: bool, transparent: bool) -> Command {
    Command::Run(Options {
        path: (!path.is_empty()).then(|| PathBuf::from(path)),
        shuffle,
        color,
        transparent,
    })
}

#[test]
fn no_path_means_last_deck() {
    assert_eq!(parse_args(Vec::<String>::new()), Ok(run("", false)));
}

#[test]
fn path_only() {
    assert_eq!(parse_args(["decks/"]), Ok(run("decks/", false)));
}

#[test]
fn shuffle_flags_in_any_position() {
    assert_eq!(parse_args(["-s"]), Ok(run("", true)));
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

#[test]
fn color_is_off_by_default() {
    assert_eq!(
        parse_args(["deck.md"]),
        Ok(run_with("deck.md", false, false))
    );
}

#[test]
fn color_flags() {
    assert_eq!(parse_args(["-c"]), Ok(run_with("", false, true)));
    assert_eq!(
        parse_args(["--color", "deck.md"]),
        Ok(run_with("deck.md", false, true))
    );
}

#[test]
fn combined_short_flags() {
    assert_eq!(parse_args(["-sc"]), Ok(run_with("", true, true)));
    assert_eq!(parse_args(["-cs", "d/"]), Ok(run_with("d/", true, true)));
    assert!(
        parse_args(["-sx"])
            .unwrap_err()
            .starts_with("Unknown option: -x")
    );
}

#[test]
fn transparent_is_off_by_default() {
    assert_eq!(
        parse_args(["deck.md"]),
        Ok(run_full("deck.md", false, false, false))
    );
}

#[test]
fn transparent_flags() {
    assert_eq!(parse_args(["-t"]), Ok(run_full("", false, false, true)));
    assert_eq!(
        parse_args(["--transparent", "deck.md"]),
        Ok(run_full("deck.md", false, false, true))
    );
    assert_eq!(parse_args(["-sct"]), Ok(run_full("", true, true, true)));
}

#[test]
fn dot_opens_the_current_directory() {
    assert_eq!(parse_args(["."]), Ok(run(".", false)));
}
