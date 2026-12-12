//! Remembers the last opened deck, so that `mdflash` without a path continues there.
//!
//! The path is stored as plain text in the user's state directory:
//! - Linux: `$XDG_STATE_HOME/mdflash/last_deck` (usually `~/.local/state/mdflash/last_deck`)
//! - macOS: `~/Library/Application Support/mdflash/last_deck`
//! - Windows: `%LOCALAPPDATA%\mdflash\last_deck`
//!
//! Errors are ignored on purpose: a missing or unwritable file only means that `mdflash`
//! opens the current directory instead.

use std::fs;
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "last_deck";

/// Location of the file holding the last deck path, if the platform has a state directory.
pub fn default_file() -> Option<PathBuf> {
    dirs::state_dir()
        .or_else(dirs::data_local_dir)
        .map(|dir| dir.join("mdflash").join(FILE_NAME))
}

/// Reads the last deck from `file`. Returns `None` if nothing was saved or the deck no
/// longer exists.
pub fn load(file: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(file).ok()?;
    let path = PathBuf::from(content.trim_end_matches(['\n', '\r']));
    (!path.as_os_str().is_empty() && path.is_file()).then_some(path)
}

/// Saves `deck` to `file`. Paths that are not valid UTF-8 are not saved.
pub fn save(file: &Path, deck: &Path) {
    let Some(text) = deck.to_str() else {
        return;
    };
    if let Some(parent) = file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(file, format!("{text}\n"));
}
