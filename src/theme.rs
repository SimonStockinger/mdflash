//! All styles used by the UI in one place.
//!
//! Without `--color` the UI only uses text attributes (bold, italic, reversed, ...).
//! With `--color` a calm palette of the 16 standard ANSI colors is used.
//!
//! By default the whole screen is filled with a dark grey background and light text, so the
//! UI looks the same in any terminal. With `--transparent` the terminal's own background and
//! foreground are kept instead.

use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Base style of the whole screen (background and default text color)
    pub background: Style,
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
    pub fn new(color: bool, transparent: bool) -> Self {
        let theme = if color {
            Self::colored()
        } else {
            Self::plain()
        };
        if transparent {
            theme.transparent()
        } else {
            theme
        }
    }

    /// Dark grey background with light text (256-color palette, works without true color).
    fn dark_background() -> Style {
        Style::default()
            .bg(Color::Indexed(235))
            .fg(Color::Indexed(252))
    }

    /// Keeps the terminal's own background and foreground.
    pub fn transparent(self) -> Self {
        Self {
            background: Style::default(),
            ..self
        }
    }

    /// No colors, only text attributes.
    pub fn plain() -> Self {
        let none = Style::default();
        Self {
            background: Self::dark_background(),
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
            background: Self::dark_background(),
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
