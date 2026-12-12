use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::{Block, BorderType, List, ListItem, Padding, Paragraph, Widget, Wrap};

use crate::app::{App, AppMode};
use crate::model::CardKind;
use crate::parsing::parse_markdown::parse_markdown_to_text;

pub fn render(frame: &mut Frame, app: &App) {
    match app.mode {
        AppMode::Directory => render_directory_view(frame, app),
        AppMode::DirectFile => render_card_view(frame, app),
    }
}

pub fn render_directory_view(frame: &mut Frame, app: &App) {
    let [border_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(frame.area());
    let [inner_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(border_area);

    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Directory Browser ")
        .fg(Color::DarkGray)
        .render(border_area, frame.buffer_mut());

    let items = app
        .dir_files
        .iter()
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        })
        .map(|path| {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_string_lossy().into_owned());

            ListItem::new(name)
        });

    let list = List::new(items);
    list.render(inner_area, frame.buffer_mut());
}

pub fn render_card_view(frame: &mut Frame, app: &App) {
    let deck = match &app.deck {
        Some(d) => d,
        None => return,
    };

    let chunks = Layout::vertical([
        Constraint::Length(3), // Header
        Constraint::Fill(1),   // Flashcard
        Constraint::Length(2), // Help & Navigation
    ])
    .margin(1)
    .split(frame.area());

    let progress = if !deck.flashcards.is_empty() {
        format!("{}/{}", app.current_card_index + 1, deck.flashcards.len())
    } else {
        "0/0".to_string()
    };

    let title_block = Paragraph::new(format!("Deck: {} | Card: {}", deck.title, progress))
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .padding(Padding::horizontal(1)),
        )
        .style(Style::default().fg(Color::Cyan));
    title_block.render(chunks[0], frame.buffer_mut());

    if let Some(card) = deck.flashcards.get(app.current_card_index) {
        let kind_badge = match card.kind {
            CardKind::SingleLine => " [Single-Line] ",
            CardKind::Reversed => " [Reversed ⇄] ",
            CardKind::MultiLine => " [Multi-Line] ",
            CardKind::Cloze => " [Cloze] ",
        };

        let title = if app.show_answer {
            format!(" Card (Revealed){} ", kind_badge)
        } else {
            format!(" Card{} ", kind_badge)
        };

        let raw_text = if app.show_answer {
            format!(
                "{}\n\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n{}",
                card.question, card.answer
            )
        } else {
            card.question.clone()
        };

        let styled_text = parse_markdown_to_text(&raw_text);

        let card_block = Paragraph::new(styled_text)
            .block(
                Block::bordered()
                    .title(title)
                    .border_type(BorderType::Double)
                    .padding(Padding::symmetric(3, 2))
                    .fg(if app.show_answer {
                        Color::Green
                    } else {
                        Color::Yellow
                    }),
            )
            .scroll((app.scroll_offset, 0))
            .wrap(Wrap { trim: false });

        card_block.render(chunks[1], frame.buffer_mut());
    } else {
        let empty_block = Paragraph::new("No Flashcards found.")
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .padding(Padding::uniform(1)),
            )
            .style(Style::default().fg(Color::Red));
        empty_block.render(chunks[1], frame.buffer_mut());
    }

    let help_text = Paragraph::new(
        "[Space] Show Answer  |  [↑ / ↓] Scroll  |  [→ / N] Next  |  [← / B] Back  |  [Esc / Q] Quit",
    )
    .style(Style::default().fg(Color::DarkGray));
    help_text.render(chunks[2], frame.buffer_mut());
}
