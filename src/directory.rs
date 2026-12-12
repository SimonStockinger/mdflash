use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::parsing::parse_markdown::parse_markdown_deck;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Parent,
    Directory,
    Deck,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    pub kind: EntryKind,
    pub path: PathBuf,
    /// File or directory name shown in the list
    pub name: String,
    /// Deck title from the frontmatter (decks only)
    pub title: Option<String>,
    /// Number of cards, `None` if the file could not be read (decks only)
    pub card_count: Option<usize>,
}

fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

/// Lists the parent directory, all visible subdirectories and all Markdown decks of `dir`.
/// Directories come first, both groups are sorted case-insensitively.
pub fn list_directory(dir: &Path) -> io::Result<Vec<DirEntry>> {
    let mut dirs = Vec::new();
    let mut decks = Vec::new();

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        if is_hidden(&name) {
            continue;
        }

        if path.is_dir() {
            dirs.push(DirEntry {
                kind: EntryKind::Directory,
                path,
                name,
                title: None,
                card_count: None,
            });
        } else if path.is_file() && is_markdown(&path) {
            let deck = fs::read_to_string(&path)
                .ok()
                .map(|content| parse_markdown_deck(&path, &content));
            decks.push(DirEntry {
                kind: EntryKind::Deck,
                title: deck.as_ref().map(|d| d.title.clone()),
                card_count: deck.as_ref().map(|d| d.flashcards.len()),
                path,
                name,
            });
        }
    }

    let by_name = |a: &DirEntry, b: &DirEntry| a.name.to_lowercase().cmp(&b.name.to_lowercase());
    dirs.sort_by(by_name);
    decks.sort_by(by_name);

    let mut entries = Vec::with_capacity(dirs.len() + decks.len() + 1);
    if let Some(parent) = dir.parent() {
        entries.push(DirEntry {
            kind: EntryKind::Parent,
            path: parent.to_path_buf(),
            name: "..".to_string(),
            title: None,
            card_count: None,
        });
    }
    entries.extend(dirs);
    entries.extend(decks);
    Ok(entries)
}
