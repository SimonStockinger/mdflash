use std::path::PathBuf;

#[derive(Debug, Default, Clone)]
pub struct CardDeck {
    pub title: String,
    pub tags: Vec<String>,
    pub path: PathBuf,
    pub flashcards: Vec<FlashCard>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardKind {
    SingleLine,
    Reversed,
    MultiLine,
    Cloze,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashCard {
    pub question: String,
    pub answer: String,
    pub kind: CardKind,
}
