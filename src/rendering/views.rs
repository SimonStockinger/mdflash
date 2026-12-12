use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, List, ListItem, ListState, Padding, Paragraph, StatefulWidget, Widget, Wrap,
};

use crate::app::{App, Screen};
use crate::directory::{DirEntry, EntryKind};
use crate::model::CardKind;
use crate::parsing::parse_markdown::parse_markdown_to_text;
use crate::theme::Theme;

pub fn render(frame: &mut Frame, app: &App, theme: &Theme) {
    // Fill the whole screen first; the widgets below only patch their own styles on top.
    Block::new()
        .style(theme.background)
        .render(frame.area(), frame.buffer_mut());

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3), // Header
        Constraint::Fill(1),   // Directory list or flashcard
        Constraint::Length(2), // Status, help & navigation
    ])
    .margin(1)
    .areas(frame.area());

    match app.screen {
        Screen::Directory => render_directory_view(frame, app, theme, header, body),
        Screen::Deck => render_card_view(frame, app, theme, header, body),
    }
    render_footer(frame, app, theme, footer);
}

fn render_header(frame: &mut Frame, theme: &Theme, area: Rect, title: String, app: &App) {
    let mut spans = vec![Span::styled(title, theme.header)];
    if app.shuffle {
        spans.push(Span::styled("  ·  shuffled", theme.muted));
    }

    Paragraph::new(Line::from(spans))
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(theme.border)
                .padding(Padding::horizontal(1)),
        )
        .render(area, frame.buffer_mut());
}

pub fn render_directory_view(
    frame: &mut Frame,
    app: &App,
    theme: &Theme,
    header: Rect,
    body: Rect,
) {
    let dir = app
        .dir
        .as_ref()
        .map(|d| d.display().to_string())
        .unwrap_or_default();
    render_header(frame, theme, header, dir, app);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.border)
        .title(Span::styled(" Decks ", theme.muted))
        .padding(Padding::horizontal(1));

    if app.entries.is_empty() {
        Paragraph::new(Span::styled("No decks or folders here.", theme.muted))
            .block(block)
            .render(body, frame.buffer_mut());
        return;
    }

    let items: Vec<ListItem> = app
        .entries
        .iter()
        .map(|entry| directory_item(entry, theme))
        .collect();
    let list = List::new(items)
        .block(block)
        .highlight_style(theme.selection)
        .highlight_symbol("› ");

    let mut state = ListState::default().with_selected(Some(app.selected));
    StatefulWidget::render(list, body, frame.buffer_mut(), &mut state);
}

fn directory_item(entry: &DirEntry, theme: &Theme) -> ListItem<'static> {
    let line = match entry.kind {
        EntryKind::Parent => Line::from(Span::styled("..", theme.muted)),
        EntryKind::Directory => {
            Line::from(Span::styled(format!("{}/", entry.name), theme.directory))
        }
        EntryKind::Deck => {
            let mut spans = vec![Span::raw(entry.name.clone())];
            if let Some(title) = entry.title.as_ref().filter(|t| **t != stem(&entry.name)) {
                spans.push(Span::raw("  "));
                spans.push(Span::styled(title.clone(), theme.deck_title));
            }
            let count = match entry.card_count {
                Some(1) => "  · 1 card".to_string(),
                Some(n) => format!("  · {n} cards"),
                None => "  · unreadable".to_string(),
            };
            spans.push(Span::styled(count, theme.muted));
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

pub fn render_card_view(frame: &mut Frame, app: &App, theme: &Theme, header: Rect, body: Rect) {
    let Some(deck) = &app.deck else {
        return;
    };

    let progress = if app.order.is_empty() {
        "0/0".to_string()
    } else {
        format!("{}/{}", app.current_card_index + 1, app.order.len())
    };
    render_header(
        frame,
        theme,
        header,
        format!("{}  ·  {progress}", deck.title),
        app,
    );

    let Some(card) = app.current_card() else {
        Paragraph::new(Span::styled(
            "No flashcards found in this deck.",
            theme.error,
        ))
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(theme.border)
                .padding(Padding::uniform(1)),
        )
        .render(body, frame.buffer_mut());
        return;
    };

    let kind = match card.kind {
        CardKind::SingleLine => "single-line",
        CardKind::Reversed => "reversed",
        CardKind::MultiLine => "multi-line",
        CardKind::Cloze => "cloze",
    };
    let (state, border_style) = if app.show_answer {
        ("Answer", theme.answer_border)
    } else {
        ("Question", theme.question_border)
    };
    let title = Line::from(vec![
        Span::styled(format!(" {state} "), border_style),
        Span::styled(format!("· {kind} "), theme.muted),
    ]);

    let mut text = parse_markdown_to_text(&card.question, theme);
    if app.show_answer {
        text.lines.push(Line::default());
        text.lines
            .push(Line::styled("─".repeat(40), theme.separator));
        text.lines.push(Line::default());
        text.lines
            .extend(parse_markdown_to_text(&card.answer, theme).lines);
    }

    Paragraph::new(Text::from(text.lines))
        .block(
            Block::bordered()
                .title(title)
                .border_type(BorderType::Rounded)
                .border_style(border_style)
                .padding(Padding::symmetric(3, 1)),
        )
        .scroll((app.scroll_offset, 0))
        .wrap(Wrap { trim: false })
        .render(body, frame.buffer_mut());
}

fn render_footer(frame: &mut Frame, app: &App, theme: &Theme, area: Rect) {
    if let Some(status) = &app.status {
        Paragraph::new(Span::styled(status.as_str(), theme.error))
            .wrap(Wrap { trim: true })
            .render(area, frame.buffer_mut());
        return;
    }

    let keys: &[(&str, &str)] = match app.screen {
        Screen::Directory => &[
            ("↑↓", "select"),
            ("enter", "open"),
            ("←", "up"),
            ("s", "shuffle"),
            ("q", "quit"),
        ],
        Screen::Deck if app.can_go_back() => &[
            ("space", "answer"),
            ("←→", "prev/next"),
            ("↑↓", "scroll"),
            ("s", "shuffle"),
            ("esc", "decks"),
            ("q", "quit"),
        ],
        Screen::Deck => &[
            ("space", "answer"),
            ("←→", "prev/next"),
            ("↑↓", "scroll"),
            ("s", "shuffle"),
            ("q", "quit"),
        ],
    };

    let mut spans = Vec::new();
    for (i, (key, action)) in keys.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("   ", theme.muted));
        }
        spans.push(Span::raw(*key));
        spans.push(Span::styled(format!(" {action}"), theme.muted));
    }

    Paragraph::new(Line::from(spans))
        .wrap(Wrap { trim: true })
        .render(area, frame.buffer_mut());
}
