use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, List, ListItem, ListState, Padding, Paragraph, StatefulWidget, Widget, Wrap,
};

use crate::app::{App, Screen};
use crate::directory::{DirEntry, EntryKind};
use crate::model::CardKind;
use crate::parsing::parse_markdown::parse_markdown_to_text;

pub fn render(frame: &mut Frame, app: &App) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3), // Header
        Constraint::Fill(1),   // Directory list or flashcard
        Constraint::Length(2), // Status, help & navigation
    ])
    .margin(1)
    .areas(frame.area());

    match app.screen {
        Screen::Directory => render_directory_view(frame, app, header, body),
        Screen::Deck => render_card_view(frame, app, header, body),
    }
    render_footer(frame, app, footer);
}

fn header_block() -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .padding(Padding::horizontal(1))
}

fn shuffle_badge(app: &App) -> &'static str {
    if app.shuffle { "  |  Shuffle: on" } else { "" }
}

pub fn render_directory_view(frame: &mut Frame, app: &App, header: Rect, body: Rect) {
    let dir = app
        .dir
        .as_ref()
        .map(|d| d.display().to_string())
        .unwrap_or_default();

    Paragraph::new(format!("Directory: {dir}{}", shuffle_badge(app)))
        .block(header_block())
        .style(Style::default().fg(Color::Cyan))
        .render(header, frame.buffer_mut());

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Decks ")
        .padding(Padding::horizontal(1))
        .fg(Color::DarkGray);

    if app.entries.is_empty() {
        Paragraph::new("No decks or folders here.")
            .block(block)
            .render(body, frame.buffer_mut());
        return;
    }

    let items: Vec<ListItem> = app.entries.iter().map(directory_item).collect();
    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(50, 50, 70))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    let mut state = ListState::default().with_selected(Some(app.selected));
    StatefulWidget::render(list, body, frame.buffer_mut(), &mut state);
}

fn directory_item(entry: &DirEntry) -> ListItem<'static> {
    let line = match entry.kind {
        EntryKind::Parent => Line::from(Span::styled("↩ ..", Style::default().fg(Color::Gray))),
        EntryKind::Directory => Line::from(Span::styled(
            format!("📁 {}/", entry.name),
            Style::default().fg(Color::Blue),
        )),
        EntryKind::Deck => {
            let mut spans = vec![Span::styled(
                format!("📄 {}", entry.name),
                Style::default().fg(Color::White),
            )];
            if let Some(title) = entry.title.as_ref().filter(|t| **t != stem(&entry.name)) {
                spans.push(Span::styled(
                    format!("  {title}"),
                    Style::default().fg(Color::Cyan),
                ));
            }
            let count = match entry.card_count {
                Some(1) => "  (1 card)".to_string(),
                Some(n) => format!("  ({n} cards)"),
                None => "  (unreadable)".to_string(),
            };
            spans.push(Span::styled(count, Style::default().fg(Color::DarkGray)));
            Line::from(spans)
        }
    };
    ListItem::new(line)
}

fn stem(file_name: &str) -> &str {
    file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem)
}

pub fn render_card_view(frame: &mut Frame, app: &App, header: Rect, body: Rect) {
    let Some(deck) = &app.deck else {
        return;
    };

    let progress = if app.order.is_empty() {
        "0/0".to_string()
    } else {
        format!("{}/{}", app.current_card_index + 1, app.order.len())
    };

    Paragraph::new(format!(
        "Deck: {} | Card: {}{}",
        deck.title,
        progress,
        shuffle_badge(app)
    ))
    .block(header_block())
    .style(Style::default().fg(Color::Cyan))
    .render(header, frame.buffer_mut());

    let Some(card) = app.current_card() else {
        Paragraph::new("No Flashcards found.")
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .padding(Padding::uniform(1)),
            )
            .style(Style::default().fg(Color::Red))
            .render(body, frame.buffer_mut());
        return;
    };

    let kind_badge = match card.kind {
        CardKind::SingleLine => " [Single-Line] ",
        CardKind::Reversed => " [Reversed ⇄] ",
        CardKind::MultiLine => " [Multi-Line] ",
        CardKind::Cloze => " [Cloze] ",
    };

    let title = if app.show_answer {
        format!(" Card (Revealed){kind_badge}")
    } else {
        format!(" Card{kind_badge}")
    };

    let raw_text = if app.show_answer {
        format!(
            "{}\n\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n{}",
            card.question, card.answer
        )
    } else {
        card.question.clone()
    };

    Paragraph::new(parse_markdown_to_text(&raw_text))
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
        .wrap(Wrap { trim: false })
        .render(body, frame.buffer_mut());
}

fn render_footer(frame: &mut Frame, app: &App, area: Rect) {
    if let Some(status) = &app.status {
        Paragraph::new(status.as_str())
            .style(Style::default().fg(Color::Red))
            .render(area, frame.buffer_mut());
        return;
    }

    let help = match app.screen {
        Screen::Directory => {
            "[↑/↓ j/k] Select  |  [Enter/→] Open  |  [←/Backspace] Up  |  [S] Shuffle  |  [Esc/Q] Quit"
        }
        Screen::Deck if app.can_go_back() => {
            "[Space] Answer  |  [↑/↓] Scroll  |  [→/J/N] Next  |  [←/K/B] Prev  |  [S] Shuffle  |  [Esc] Decks  |  [Q] Quit"
        }
        Screen::Deck => {
            "[Space] Answer  |  [↑/↓] Scroll  |  [→/J/N] Next  |  [←/K/B] Prev  |  [S] Shuffle  |  [Esc/Q] Quit"
        }
    };

    Paragraph::new(help)
        .style(Style::default().fg(Color::DarkGray))
        .wrap(Wrap { trim: true })
        .render(area, frame.buffer_mut());
}
