//! All styles used by the UI in one place.
//!
//! Without `--color` the UI only uses text attributes (bold, italic, reversed, ...) and the
//! terminal's own foreground and background, so it is readable with any terminal theme.
//! With `--color` a calm palette of the 16 standard ANSI colors is used; these are defined by
//! the terminal theme as well, so they adapt to light and dark backgrounds.

use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Secondary information: help line, card counts, card type badge
    pub muted: Style,
    /// Header line (deck or directory name)
    pub header: Style,
    /// Border of the header and the directory list
    pub border: Style,
    /// Card border while only the question is shown
    pub question_border: Style,
    /// Card border after the answer was revealed
    pub answer_border: Style,
    /// Line between question and answer
    pub separator: Style,
    /// Selected entry in the directory list
    pub selection: Style,
    /// Folders in the directory list
    pub directory: Style,
    /// Deck title next to the file name
    pub deck_title: Style,
    /// Inline code and code blocks
    pub code: Style,
    /// Rendered LaTeX
    pub math: Style,
    /// Error and status messages
    pub error: Style,
}

impl Theme {
    pub fn new(color: bool) -> Self {
        if color {
            Self::colored()
        } else {
            Self::plain()
        }
    }

    /// No colors, only text attributes.
    pub fn plain() -> Self {
        let none = Style::default();
        Self {
            muted: none.add_modifier(Modifier::DIM),
            header: none.add_modifier(Modifier::BOLD),
            border: none,
            question_border: none,
            answer_border: none.add_modifier(Modifier::BOLD),
            separator: none.add_modifier(Modifier::DIM),
            selection: none.add_modifier(Modifier::REVERSED),
            directory: none.add_modifier(Modifier::BOLD),
            deck_title: none.add_modifier(Modifier::ITALIC),
            code: none,
            math: none,
            error: none.add_modifier(Modifier::BOLD),
        }
    }

    /// Calm palette based on the standard ANSI colors.
    pub fn colored() -> Self {
        let none = Style::default();
        Self {
            muted: none.fg(Color::Gray),
            header: none.fg(Color::LightBlue).add_modifier(Modifier::BOLD),
            border: none.fg(Color::Gray),
            question_border: none.fg(Color::Blue),
            answer_border: none.fg(Color::Green),
            separator: none.fg(Color::Gray),
            selection: none
                .fg(Color::Black)
                .bg(Color::LightBlue)
                .add_modifier(Modifier::BOLD),
            directory: none.fg(Color::LightBlue).add_modifier(Modifier::BOLD),
            deck_title: none.fg(Color::Cyan),
            code: none.fg(Color::Yellow),
            math: none.fg(Color::Cyan),
            error: none.fg(Color::LightRed).add_modifier(Modifier::BOLD),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::plain()
    }
}
