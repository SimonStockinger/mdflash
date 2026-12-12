use std::fs;
use std::path::PathBuf;

use color_eyre::eyre::{Result, eyre};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};

use crate::model::CardDeck;
use crate::parsing::parse_markdown::parse_markdown_deck;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Directory,
    DirectFile,
}

#[derive(Debug)]
pub struct App {
    pub mode: AppMode,
    pub path: PathBuf,
    pub dir_files: Vec<PathBuf>,
    pub deck: Option<CardDeck>,
    pub current_card_index: usize,
    pub show_answer: bool,
    pub scroll_offset: u16,
    pub should_quit: bool,
}

impl App {
    /// Opens `path` as a single deck file or as a directory of decks.
    pub fn open(path: PathBuf) -> Result<Self> {
        if !path.exists() {
            return Err(eyre!("Path does not exist: {}", path.display()));
        }

        if path.is_file() {
            let content = fs::read_to_string(&path)?;
            let deck = parse_markdown_deck(&path, &content);
            Ok(Self::with_deck(path, deck))
        } else {
            let dir_files = fs::read_dir(&path)?
                .map(|res| res.map(|e| e.path()))
                .collect::<std::io::Result<Vec<_>>>()?;
            Ok(Self {
                mode: AppMode::Directory,
                path,
                dir_files,
                deck: None,
                current_card_index: 0,
                show_answer: false,
                scroll_offset: 0,
                should_quit: false,
            })
        }
    }

    pub fn with_deck(path: PathBuf, deck: CardDeck) -> Self {
        Self {
            mode: AppMode::DirectFile,
            path,
            dir_files: Vec::new(),
            deck: Some(deck),
            current_card_index: 0,
            show_answer: false,
            scroll_offset: 0,
            should_quit: false,
        }
    }

    pub fn card_count(&self) -> usize {
        self.deck.as_ref().map_or(0, |d| d.flashcards.len())
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        // Some platforms (e.g. Windows) also report key releases; only react to presses.
        if key.kind != KeyEventKind::Press {
            return;
        }

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char(' ') => self.toggle_answer(),
            KeyCode::Up => self.scroll_offset = self.scroll_offset.saturating_sub(1),
            KeyCode::Down => self.scroll_offset = self.scroll_offset.saturating_add(1),
            KeyCode::Right | KeyCode::Char('j') | KeyCode::Char('n') => self.next_card(),
            KeyCode::Left | KeyCode::Char('k') | KeyCode::Char('b') => self.previous_card(),
            _ => {}
        }
    }

    pub fn toggle_answer(&mut self) {
        self.show_answer = !self.show_answer;
        self.scroll_offset = 0;
    }

    pub fn next_card(&mut self) {
        if self.current_card_index + 1 < self.card_count() {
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
}
