use std::fs;
use std::path::PathBuf;

use mdflash::last_deck::{load, save};

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mdflash-last-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn save_and_load_round_trip() {
    let dir = temp_dir("roundtrip");
    let deck = dir.join("my deck.md");
    fs::write(&deck, "Q::A").unwrap();
    let file = dir.join("state").join("mdflash").join("last_deck");

    save(&file, &deck); // creates missing directories
    assert_eq!(load(&file), Some(deck));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn nothing_saved_yet() {
    let dir = temp_dir("missing");
    assert_eq!(load(&dir.join("last_deck")), None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn deleted_deck_is_ignored() {
    let dir = temp_dir("deleted");
    let deck = dir.join("gone.md");
    fs::write(&deck, "Q::A").unwrap();
    let file = dir.join("last_deck");

    save(&file, &deck);
    fs::remove_file(&deck).unwrap();
    assert_eq!(load(&file), None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empty_file_is_ignored() {
    let dir = temp_dir("empty");
    let file = dir.join("last_deck");
    fs::write(&file, "").unwrap();
    assert_eq!(load(&file), None);
    let _ = fs::remove_dir_all(&dir);
}
