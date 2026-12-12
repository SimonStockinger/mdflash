use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use mdflash::app::App;
use mdflash::model::{CardDeck, CardKind, FlashCard};

fn app_with_cards(n: usize) -> App {
    let flashcards = (0..n)
        .map(|i| FlashCard {
            question: format!("q{i}"),
            answer: format!("a{i}"),
            kind: CardKind::SingleLine,
        })
        .collect();
    let deck = CardDeck {
        flashcards,
        ..Default::default()
    };
    App::with_deck(PathBuf::from("deck.md"), deck)
}

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn navigation_stays_in_bounds() {
    let mut app = app_with_cards(2);
    app.handle_key(press(KeyCode::Left));
    assert_eq!(app.current_card_index, 0);
    app.handle_key(press(KeyCode::Right));
    app.handle_key(press(KeyCode::Right));
    assert_eq!(app.current_card_index, 1);
}

#[test]
fn changing_card_hides_answer() {
    let mut app = app_with_cards(2);
    app.handle_key(press(KeyCode::Char(' ')));
    assert!(app.show_answer);
    app.handle_key(press(KeyCode::Right));
    assert!(!app.show_answer);
}

#[test]
fn key_release_is_ignored() {
    let mut app = app_with_cards(3);
    let mut release = press(KeyCode::Right);
    release.kind = KeyEventKind::Release;
    app.handle_key(release);
    assert_eq!(app.current_card_index, 0);
}

#[test]
fn quit_keys() {
    let mut app = app_with_cards(1);
    app.handle_key(press(KeyCode::Char('q')));
    assert!(app.should_quit);
}
