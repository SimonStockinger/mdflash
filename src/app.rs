use std::fs;
use std::path::{Path, PathBuf};

use color_eyre::eyre::{Result, eyre};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::directory::{DirEntry, EntryKind, list_directory};
use crate::model::{CardDeck, FlashCard};
use crate::parsing::parse_markdown::parse_markdown_deck;
use crate::shuffle::{Rng, shuffle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Directory,
    Deck,
}

#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub shuffle: bool,
    pub should_quit: bool,
    /// Message shown in the footer, e.g. when a file could not be opened
    pub status: Option<String>,

    // Directory browser; `dir` is `None` when a single file was opened directly
    pub dir: Option<PathBuf>,
    pub entries: Vec<DirEntry>,
    pub selected: usize,

    // Deck view
    pub deck: Option<CardDeck>,
    /// File of the most recently opened deck (absolute path), to be remembered for the next start
    pub last_opened: Option<PathBuf>,
    /// Order in which the cards are shown (indices into `deck.flashcards`)
    pub order: Vec<usize>,
    pub current_card_index: usize,
    pub show_answer: bool,
    pub scroll_offset: u16,

    rng: Rng,
}

impl App {
    fn empty(shuffle: bool) -> Self {
        Self {
            screen: Screen::Directory,
            shuffle,
            should_quit: false,
            status: None,
            dir: None,
            entries: Vec::new(),
            selected: 0,
            deck: None,
            last_opened: None,
            order: Vec::new(),
            current_card_index: 0,
            show_answer: false,
            scroll_offset: 0,
            rng: Rng::from_entropy(),
        }
    }

    /// Opens `path` as a single deck file or as a directory of decks.
    pub fn open(path: &Path, shuffle: bool) -> Result<Self> {
        if !path.exists() {
            return Err(eyre!("Path does not exist: {}", path.display()));
        }

        let mut app = Self::empty(shuffle);
        if path.is_file() {
            app.open_deck_file(path)?;
        } else {
            app.change_dir(path.canonicalize()?)?;
        }
        Ok(app)
    }

    /// Opens the deck at `path` inside the browser of its folder, so that `Esc` leads to the
    /// folder with the deck selected. Used to continue with the last opened deck.
    pub fn resume(path: &Path, shuffle: bool) -> Result<Self> {
        let path = path.canonicalize()?;
        let dir = path
            .parent()
            .ok_or_else(|| eyre!("Deck has no parent directory: {}", path.display()))?;

        let mut app = Self::empty(shuffle);
        app.change_dir(dir.to_path_buf())?;
        if let Some(index) = app.entries.iter().position(|e| e.path == path) {
            app.selected = index;
        }
        app.open_deck_file(&path)?;
        Ok(app)
    }

    /// Creates an app that shows `deck` directly, without a directory to return to.
    pub fn with_deck(deck: CardDeck, shuffle: bool) -> Self {
        let mut app = Self::empty(shuffle);
        app.show_deck(deck);
        app
    }

    /// Uses a fixed seed so that shuffling is reproducible (for tests).
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.rng = Rng::new(seed);
        if self.shuffle {
            self.reset_order();
        }
        self
    }

    // --- Directory ---------------------------------------------------------

    fn change_dir(&mut self, dir: PathBuf) -> Result<()> {
        let entries = list_directory(&dir)?;
        let previous = self.dir.replace(dir);

        // When going up, keep the directory we came from selected
        self.selected = previous
            .and_then(|prev| entries.iter().position(|e| e.path == prev))
            .unwrap_or(0);
        self.entries = entries;
        self.screen = Screen::Directory;
        Ok(())
    }

    pub fn selected_entry(&self) -> Option<&DirEntry> {
        self.entries.get(self.selected)
    }

    fn open_selected(&mut self) {
        let Some(entry) = self.selected_entry().cloned() else {
            return;
        };

        let result = match entry.kind {
            EntryKind::Parent | EntryKind::Directory => self.change_dir(entry.path.clone()),
            EntryKind::Deck => self.open_deck_file(&entry.path),
        };

        if let Err(err) = result {
            self.status = Some(format!("Could not open {}: {err}", entry.name));
        }
    }

    fn go_to_parent(&mut self) {
        let parent = self
            .dir
            .as_ref()
            .and_then(|d| d.parent())
            .map(Path::to_path_buf);
        if let Some(parent) = parent
            && let Err(err) = self.change_dir(parent)
        {
            self.status = Some(format!("Could not open parent directory: {err}"));
        }
    }

    fn select_previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    fn select_next(&mut self) {
        if self.selected + 1 < self.entries.len() {
            self.selected += 1;
        }
    }

    // --- Deck --------------------------------------------------------------

    fn open_deck_file(&mut self, path: &Path) -> Result<()> {
        let content = fs::read_to_string(path)?;
        self.show_deck(parse_markdown_deck(path, &content));
        self.last_opened = Some(path.canonicalize()?);
        Ok(())
    }

    pub fn show_deck(&mut self, deck: CardDeck) {
        self.deck = Some(deck);
        self.screen = Screen::Deck;
        self.reset_order();
    }

    /// Restores the file order, or reshuffles if shuffle mode is on.
    fn reset_order(&mut self) {
        self.order = (0..self.card_count()).collect();
        if self.shuffle {
            shuffle(&mut self.order, &mut self.rng);
        }
        self.current_card_index = 0;
        self.reset_card_view();
    }

    pub fn card_count(&self) -> usize {
        self.deck.as_ref().map_or(0, |d| d.flashcards.len())
    }

    pub fn current_card(&self) -> Option<&FlashCard> {
        let index = *self.order.get(self.current_card_index)?;
        self.deck.as_ref()?.flashcards.get(index)
    }

    /// Whether `Esc` in the deck view leads back to a directory listing.
    pub fn can_go_back(&self) -> bool {
        self.dir.is_some()
    }

    fn close_deck(&mut self) {
        if self.can_go_back() {
            self.deck = None;
            self.order.clear();
            self.screen = Screen::Directory;
        } else {
            self.should_quit = true;
        }
    }

    pub fn toggle_answer(&mut self) {
        self.show_answer = !self.show_answer;
        self.scroll_offset = 0;
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        self.reset_order();
    }

    pub fn next_card(&mut self) {
        if self.current_card_index + 1 < self.order.len() {
            self.current_card_index += 1;
            self.reset_card_view();
        }
    }

    pub fn previous_card(&mut self) {
        if self.current_card_index > 0 {
            self.current_card_index -= 1;
            self.reset_card_view();
        }
    }

    fn reset_card_view(&mut self) {
        self.show_answer = false;
        self.scroll_offset = 0;
    }

    // --- Input -------------------------------------------------------------

    pub fn handle_key(&mut self, key: KeyEvent) {
        // Some platforms (e.g. Windows) also report key releases; only react to presses.
        if key.kind != KeyEventKind::Press {
            return;
        }

        self.status = None;
        match self.screen {
            Screen::Directory => self.handle_directory_key(key.code),
            Screen::Deck => self.handle_deck_key(key.code),
        }
    }

    fn handle_directory_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') => self.select_previous(),
            KeyCode::Down | KeyCode::Char('j') => self.select_next(),
            KeyCode::Home | KeyCode::Char('g') => self.selected = 0,
            KeyCode::End | KeyCode::Char('G') => {
                self.selected = self.entries.len().saturating_sub(1)
            }
            KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => self.open_selected(),
            KeyCode::Backspace | KeyCode::Left | KeyCode::Char('h') => self.go_to_parent(),
            KeyCode::Char('s') => self.shuffle = !self.shuffle,
            _ => {}
        }
    }

    fn handle_deck_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Esc | KeyCode::Backspace => self.close_deck(),
            KeyCode::Char(' ') | KeyCode::Enter => self.toggle_answer(),
            KeyCode::Up => self.scroll_offset = self.scroll_offset.saturating_sub(1),
            KeyCode::Down => self.scroll_offset = self.scroll_offset.saturating_add(1),
            KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('n') => self.next_card(),
            KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('b') => self.previous_card(),
            KeyCode::Char('s') => self.toggle_shuffle(),
            _ => {}
        }
    }
}
