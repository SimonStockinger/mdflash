use std::fs;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use mdflash::app::{App, Screen};
use mdflash::directory::EntryKind;
use mdflash::model::{CardDeck, CardKind, FlashCard};

fn deck_with_cards(n: usize) -> CardDeck {
    let flashcards = (0..n)
        .map(|i| FlashCard {
            question: format!("q{i}"),
            answer: format!("a{i}"),
            kind: CardKind::SingleLine,
        })
        .collect();
    CardDeck {
        flashcards,
        ..Default::default()
    }
}

fn app_with_cards(n: usize) -> App {
    App::with_deck(deck_with_cards(n), false)
}

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// A temporary directory that is removed again when the test ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("mdflash-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(app: &App) -> Vec<&str> {
    app.entries.iter().map(|e| e.name.as_str()).collect()
}

// --- Deck view ---------------------------------------------------------------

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

    // Without a directory to return to, Esc quits as well
    let mut app = app_with_cards(1);
    app.handle_key(press(KeyCode::Esc));
    assert!(app.should_quit);
}

// --- Shuffle -----------------------------------------------------------------

fn shown_questions(app: &mut App) -> Vec<String> {
    let mut questions = Vec::new();
    for _ in 0..app.order.len() {
        questions.push(app.current_card().unwrap().question.clone());
        app.next_card();
    }
    questions
}

#[test]
fn without_shuffle_cards_keep_file_order() {
    let mut app = app_with_cards(5);
    assert_eq!(shown_questions(&mut app), ["q0", "q1", "q2", "q3", "q4"]);
}

#[test]
fn shuffle_shows_every_card_exactly_once() {
    let mut app = App::with_deck(deck_with_cards(20), true).with_seed(42);
    let mut questions = shown_questions(&mut app);
    let in_file_order: Vec<String> = (0..20).map(|i| format!("q{i}")).collect();
    assert_ne!(questions, in_file_order);

    questions.sort_by_key(|q| q[1..].parse::<usize>().unwrap());
    assert_eq!(questions, in_file_order);
}

#[test]
fn shuffle_does_not_modify_the_deck() {
    let app = App::with_deck(deck_with_cards(10), true).with_seed(7);
    let deck = app.deck.as_ref().unwrap();
    assert_eq!(deck.flashcards[0].question, "q0");
    assert_eq!(deck.flashcards[9].question, "q9");
}

#[test]
fn toggling_shuffle_restarts_the_deck() {
    let mut app = App::with_deck(deck_with_cards(10), false).with_seed(1);
    app.next_card();
    app.next_card();
    app.handle_key(press(KeyCode::Char('s')));
    assert!(app.shuffle);
    assert_eq!(app.current_card_index, 0);

    app.handle_key(press(KeyCode::Char('s')));
    assert!(!app.shuffle);
    assert_eq!(app.order, (0..10).collect::<Vec<_>>());
}

// --- Directory browser -------------------------------------------------------

fn sample_tree(name: &str) -> TempDir {
    let tmp = TempDir::new(name);
    let root = tmp.path();
    fs::write(
        root.join("b_deck.md"),
        "---\ndeck: Bravo\n---\nQ1::A1\nQ2::A2",
    )
    .unwrap();
    fs::write(root.join("A_deck.md"), "Q::A").unwrap();
    fs::write(root.join("notes.txt"), "ignored").unwrap();
    fs::write(root.join(".hidden.md"), "Q::A").unwrap();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("sub").join("inner.md"), "X::Y").unwrap();
    tmp
}

#[test]
fn directory_lists_folders_first_then_decks() {
    let tmp = sample_tree("list");
    let app = App::open(tmp.path(), false).unwrap();

    assert_eq!(app.screen, Screen::Directory);
    assert_eq!(names(&app), ["..", "sub", "A_deck.md", "b_deck.md"]);

    let bravo = &app.entries[3];
    assert_eq!(bravo.kind, EntryKind::Deck);
    assert_eq!(bravo.title.as_deref(), Some("Bravo"));
    assert_eq!(bravo.card_count, Some(2));
}

#[test]
fn open_deck_and_return_to_directory() {
    let tmp = sample_tree("open");
    let mut app = App::open(tmp.path(), false).unwrap();

    app.handle_key(press(KeyCode::Char('G'))); // last entry: b_deck.md
    app.handle_key(press(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Deck);
    assert_eq!(app.deck.as_ref().unwrap().title, "Bravo");
    assert_eq!(app.card_count(), 2);

    app.handle_key(press(KeyCode::Esc));
    assert_eq!(app.screen, Screen::Directory);
    assert!(!app.should_quit);
    assert_eq!(app.selected_entry().unwrap().name, "b_deck.md");
}

#[test]
fn enter_subdirectory_and_go_back_up() {
    let tmp = sample_tree("subdir");
    let mut app = App::open(tmp.path(), false).unwrap();

    app.handle_key(press(KeyCode::Down)); // "sub"
    app.handle_key(press(KeyCode::Enter));
    assert_eq!(app.dir.as_deref(), Some(tmp.path().join("sub").as_path()));
    assert_eq!(names(&app), ["..", "inner.md"]);

    app.handle_key(press(KeyCode::Backspace));
    assert_eq!(app.dir.as_deref(), Some(tmp.path()));
    // The folder we came from stays selected
    assert_eq!(app.selected_entry().unwrap().name, "sub");
}

#[test]
fn selection_stays_in_bounds() {
    let tmp = sample_tree("bounds");
    let mut app = App::open(tmp.path(), false).unwrap();

    app.handle_key(press(KeyCode::Up));
    assert_eq!(app.selected, 0);
    for _ in 0..10 {
        app.handle_key(press(KeyCode::Down));
    }
    assert_eq!(app.selected, app.entries.len() - 1);
}

#[test]
fn shuffle_flag_applies_to_decks_opened_from_directory() {
    let tmp = TempDir::new("shuffle-dir");
    let content: String = (0..30).map(|i| format!("Q{i}::A{i}\n")).collect();
    fs::write(tmp.path().join("deck.md"), content).unwrap();

    let mut app = App::open(tmp.path(), true).unwrap().with_seed(3);
    app.handle_key(press(KeyCode::Char('G')));
    app.handle_key(press(KeyCode::Enter));
    assert_eq!(app.screen, Screen::Deck);
    assert_ne!(app.order, (0..30).collect::<Vec<_>>());
}

#[test]
fn opening_a_missing_path_fails() {
    assert!(App::open(Path::new("/definitely/not/here"), false).is_err());
}

// --- Last opened deck ----------------------------------------------------------

#[test]
fn opened_decks_are_remembered() {
    let tmp = sample_tree("remember");
    let mut app = App::open(tmp.path(), false).unwrap();
    assert_eq!(app.last_opened, None);

    app.handle_key(press(KeyCode::Char('G'))); // b_deck.md
    app.handle_key(press(KeyCode::Enter));
    assert_eq!(app.last_opened, Some(tmp.path().join("b_deck.md")));

    let direct = App::open(&tmp.path().join("sub").join("inner.md"), false).unwrap();
    assert_eq!(
        direct.last_opened,
        Some(tmp.path().join("sub").join("inner.md"))
    );
}

#[test]
fn resume_opens_the_deck_inside_its_folder() {
    let tmp = sample_tree("resume");
    let mut app = App::resume(&tmp.path().join("b_deck.md"), false).unwrap();

    assert_eq!(app.screen, Screen::Deck);
    assert_eq!(app.deck.as_ref().unwrap().title, "Bravo");

    // Esc leads to the deck's folder with the deck selected, instead of quitting
    app.handle_key(press(KeyCode::Esc));
    assert!(!app.should_quit);
    assert_eq!(app.screen, Screen::Directory);
    assert_eq!(app.dir.as_deref(), Some(tmp.path()));
    assert_eq!(app.selected_entry().unwrap().name, "b_deck.md");
}
