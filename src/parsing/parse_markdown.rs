use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use std::path::Path;

use crate::model::{CardDeck, CardKind, FlashCard};
use crate::parsing::parse_latex::{convert_latex_symbols, find_inline_math_end};

/// Characters that can be escaped with a backslash to show them literally.
const ESCAPABLE: &[char] = &['\\', '`', '*', '_', '~', '$', '=', ':', '#', '>', '|'];

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsedMeta {
    pub deck_name: Option<String>,
    pub tags: Vec<String>,
}

// ---------------------------------------------------------------------------
// Rendering: Markdown (+ inline LaTeX) -> styled ratatui text
// ---------------------------------------------------------------------------

fn code_style() -> Style {
    Style::default()
        .fg(Color::Yellow)
        .bg(Color::Rgb(45, 45, 45))
}

fn math_style() -> Style {
    Style::default().fg(Color::LightCyan)
}

fn emphasis_style(marker_count: usize) -> Style {
    match marker_count {
        1 => Style::default().add_modifier(Modifier::ITALIC),
        2 => Style::default().add_modifier(Modifier::BOLD),
        _ => Style::default().add_modifier(Modifier::BOLD | Modifier::ITALIC),
    }
}

fn is_fence(line: &str) -> bool {
    line.trim_start().starts_with("```")
}

/// Renders a multi-line Markdown string, including fenced code blocks and `$$` math blocks.
pub fn parse_markdown_to_text(input: &str) -> Text<'static> {
    let mut lines = Vec::new();
    let mut in_fence = false;
    let mut math_block: Option<String> = None;

    for line in input.lines() {
        let trimmed = line.trim();

        if let Some(buf) = math_block.as_mut() {
            if let Some(last) = trimmed.strip_suffix("$$") {
                buf.push_str(last);
                lines.push(math_block_line(buf));
                math_block = None;
            } else {
                buf.push_str(trimmed);
                buf.push(' ');
            }
            continue;
        }

        if is_fence(line) {
            in_fence = !in_fence;
            continue;
        }

        if in_fence {
            lines.push(Line::from(Span::styled(line.to_string(), code_style())));
            continue;
        }

        // A `$$` block that spans multiple lines
        if let Some(first) = trimmed.strip_prefix("$$")
            && !first.contains("$$")
        {
            math_block = Some(format!("{first} "));
            continue;
        }

        lines.push(parse_markdown_line(line));
    }

    if let Some(buf) = math_block {
        lines.push(math_block_line(&buf));
    }

    Text::from(lines)
}

fn math_block_line(latex: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("   {}", convert_latex_symbols(latex).trim()),
        math_style(),
    ))
}

/// Renders a single line of inline Markdown: code spans, `$math$`, `~~strike~~`,
/// `*italic*`, `**bold**`, `***both***` (and the `_` variants) and backslash escapes.
pub fn parse_markdown_line(line: &str) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut plain = String::new();
    let mut i = 0;

    let flush = |plain: &mut String, spans: &mut Vec<Span<'static>>| {
        if !plain.is_empty() {
            spans.push(Span::raw(std::mem::take(plain)));
        }
    };

    while i < line.len() {
        let rest = &line[i..];
        let Some(c) = rest.chars().next() else { break };

        // Backslash escapes
        if c == '\\'
            && let Some(next) = rest[1..].chars().next().filter(|n| ESCAPABLE.contains(n))
        {
            plain.push(next);
            i += 1 + next.len_utf8();
            continue;
        }

        // Inline code `...`
        if c == '`'
            && let Some(end) = rest[1..].find('`')
        {
            flush(&mut plain, &mut spans);
            spans.push(Span::styled(rest[1..1 + end].to_string(), code_style()));
            i += end + 2;
            continue;
        }

        // Math $$...$$ and $...$
        if c == '$' {
            if let Some(body) = rest.strip_prefix("$$") {
                if let Some(end) = body.find("$$") {
                    flush(&mut plain, &mut spans);
                    let converted = convert_latex_symbols(&body[..end]);
                    spans.push(Span::styled(converted.trim().to_string(), math_style()));
                    i += end + 4;
                    continue;
                }
            } else if let Some(end) = find_inline_math_end(&rest[1..]) {
                flush(&mut plain, &mut spans);
                spans.push(Span::styled(
                    convert_latex_symbols(&rest[1..1 + end]),
                    math_style(),
                ));
                i += end + 2;
                continue;
            }
        }

        // Strikethrough ~~...~~
        if let Some(body) = rest.strip_prefix("~~")
            && let Some(end) = body.find("~~").filter(|&e| e > 0)
        {
            flush(&mut plain, &mut spans);
            let style = Style::default().add_modifier(Modifier::CROSSED_OUT);
            push_nested(&mut spans, &body[..end], style);
            i += end + 4;
            continue;
        }

        // Bold & italic (***, **, *, ___, __, _)
        if c == '*' || c == '_' {
            let run = rest.chars().take_while(|&x| x == c).count();
            let after = &rest[run..];
            let prev = line[..i].chars().next_back();
            let next = after.chars().next();

            // `_` inside words (snake_case) never starts emphasis
            let can_open = run <= 3
                && next.is_some_and(|n| !n.is_whitespace())
                && !(c == '_' && prev.is_some_and(char::is_alphanumeric));

            if can_open && let Some(end) = find_emphasis_close(after, c, run) {
                flush(&mut plain, &mut spans);
                push_nested(&mut spans, &after[..end], emphasis_style(run));
                i += run + end + run;
                continue;
            }

            plain.push_str(&rest[..run]);
            i += run;
            continue;
        }

        plain.push(c);
        i += c.len_utf8();
    }

    flush(&mut plain, &mut spans);
    Line::from(spans)
}

/// Parses `inner` recursively so that nested formatting (e.g. code inside bold) works,
/// then applies `style` on top.
fn push_nested(spans: &mut Vec<Span<'static>>, inner: &str, style: Style) {
    for span in parse_markdown_line(inner).spans {
        spans.push(span.patch_style(style));
    }
}

/// Finds the closing emphasis run of exactly `run` markers in `s`.
fn find_emphasis_close(s: &str, marker: char, run: usize) -> Option<usize> {
    let mut j = 0;
    while j < s.len() {
        let rest = &s[j..];
        let ch = rest.chars().next()?;
        if ch == marker {
            let len = rest.chars().take_while(|&x| x == marker).count();
            if len == run && j > 0 {
                let prev = s[..j].chars().next_back()?;
                let next = rest[len..].chars().next();
                let closes_word = !(marker == '_' && next.is_some_and(char::is_alphanumeric));
                if !prev.is_whitespace() && closes_word {
                    return Some(j);
                }
            }
            j += len;
            continue;
        }
        j += ch.len_utf8();
    }
    None
}

// ---------------------------------------------------------------------------
// Deck parsing: Markdown file -> CardDeck
// ---------------------------------------------------------------------------

pub fn strip_and_parse_frontmatter(content: &str) -> (ParsedMeta, &str) {
    let mut meta = ParsedMeta::default();
    let trimmed = content.trim_start();

    let Some(rest) = trimmed.strip_prefix("---") else {
        return (meta, content);
    };
    let Some((yaml_block, body)) = rest.split_once("\n---") else {
        return (meta, content);
    };

    let mut in_tags_list = false;
    for raw_line in yaml_block.lines() {
        let line = raw_line.trim();

        if let Some(name) = line.strip_prefix("deck:") {
            in_tags_list = false;
            meta.deck_name = Some(name.trim().trim_matches(['"', '\'']).to_string());
        } else if line.starts_with("tags:") {
            in_tags_list = true;
        } else if let Some(tag) = line.strip_prefix('-').filter(|_| in_tags_list) {
            meta.tags.push(tag.trim().to_string());
        } else if !line.starts_with('#') && !line.is_empty() {
            in_tags_list = false;
        }
    }

    // Skip the rest of the closing `---` line
    let body = body.split_once('\n').map_or("", |(_, b)| b);
    (meta, body.trim_start())
}

pub fn parse_markdown_deck(path: &Path, content: &str) -> CardDeck {
    let (frontmatter, body) = strip_and_parse_frontmatter(content);

    let default_title = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Deck".to_string());

    let title = frontmatter
        .deck_name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(default_title);

    CardDeck {
        title,
        tags: frontmatter.tags,
        path: path.to_path_buf(),
        flashcards: parse_cards(body),
    }
}

pub fn parse_cards(body: &str) -> Vec<FlashCard> {
    let mut cards = Vec::new();
    let lines: Vec<&str> = body.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();

        // Code blocks outside of cards are never parsed as cards
        if is_fence(line) {
            i += 1;
            while i < lines.len() && !is_fence(lines[i]) {
                i += 1;
            }
            i += 1;
            continue;
        }

        // Skip headers, blockquotes, tables, empty lines and stray separators
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with('>')
            || line.starts_with('|')
            || is_multiline_separator(line)
        {
            i += 1;
            continue;
        }

        // Multi-line card (question followed by a line containing only "?")
        if lines
            .get(i + 1)
            .is_some_and(|l| is_multiline_separator(l.trim()))
        {
            let question = line.to_string();
            i += 2;
            let start = i;
            let mut in_fence = false;

            while i < lines.len() {
                if is_fence(lines[i]) {
                    in_fence = !in_fence;
                } else if !in_fence && starts_new_block(&lines, i) {
                    break;
                }
                i += 1;
            }

            cards.push(FlashCard {
                question,
                answer: lines[start..i].join("\n").trim().to_string(),
                kind: CardKind::MultiLine,
            });
            continue;
        }

        // Single-line (::) and reversed (:::) cards
        if let Some((pos, len)) = find_card_separator(line) {
            let q = line[..pos].trim().to_string();
            let a = line[pos + len..].trim().to_string();

            if len == 3 {
                cards.push(FlashCard {
                    question: q.clone(),
                    answer: a.clone(),
                    kind: CardKind::Reversed,
                });
                cards.push(FlashCard {
                    question: a,
                    answer: q,
                    kind: CardKind::Reversed,
                });
            } else {
                cards.push(FlashCard {
                    question: q,
                    answer: a,
                    kind: CardKind::SingleLine,
                });
            }
            i += 1;
            continue;
        }

        // Cloze deletion (==...==)
        if let Some(card) = make_cloze_card(line) {
            cards.push(card);
        }
        i += 1;
    }

    cards
}

/// Whether line `i` starts a new card or section and therefore ends a multi-line answer.
fn starts_new_block(lines: &[&str], i: usize) -> bool {
    let curr = lines[i].trim();
    curr.starts_with('#')
        || curr.starts_with('>')
        || find_card_separator(curr).is_some()
        || make_cloze_card(curr).is_some()
        || lines
            .get(i + 1)
            .is_some_and(|l| is_multiline_separator(l.trim()))
}

pub fn is_multiline_separator(line: &str) -> bool {
    line == "?"
}

/// Iterates over a line and reports for each byte position whether it is inside
/// a code span or inline math. Escaped characters (`\x`) are skipped.
fn scan_regions(line: &str, mut visit: impl FnMut(usize, &str, bool, bool) -> Option<usize>) {
    let mut in_code = false;
    let mut in_math = false;
    let mut i = 0;

    while i < line.len() {
        let rest = &line[i..];
        let Some(c) = rest.chars().next() else { break };

        if c == '\\' && !in_code {
            i += 1 + rest[1..].chars().next().map_or(0, char::len_utf8);
            continue;
        }

        if let Some(skip) = visit(i, rest, in_code, in_math) {
            i += skip;
            continue;
        }

        if c == '`' {
            in_code = !in_code;
        } else if c == '$' && !in_code {
            in_math = !in_math;
        }
        i += c.len_utf8();
    }
}

/// Finds a `::` or `:::` separator outside of code spans and math.
/// Returns its byte position and length (2 or 3).
pub fn find_card_separator(line: &str) -> Option<(usize, usize)> {
    let mut found = None;
    scan_regions(line, |pos, rest, in_code, in_math| {
        if found.is_some() {
            return Some(rest.len());
        }
        if in_code || in_math || !rest.starts_with(':') {
            return None;
        }
        let run = rest.chars().take_while(|&c| c == ':').count();
        if run == 2 || run == 3 {
            found = Some((pos, run));
        }
        Some(run)
    });
    found
}

pub fn is_cloze_line(line: &str) -> bool {
    make_cloze_card(line).is_some()
}

/// Builds a cloze card from a line with `==gap==` markers outside of code spans.
/// The opening `==` must be followed and the closing `==` preceded by a non-space
/// character, so comparisons like `a == b` are not treated as gaps.
pub fn make_cloze_card(line: &str) -> Option<FlashCard> {
    let mut question = String::new();
    let mut full_sentence = String::new();
    let mut answers = Vec::new();
    let mut copied_until = 0;

    scan_regions(line, |pos, rest, in_code, in_math| {
        if in_code || !rest.starts_with("==") {
            return None;
        }
        let body = &rest[2..];
        if !body.starts_with(|c: char| !c.is_whitespace()) {
            return None;
        }
        let end = body
            .match_indices("==")
            .map(|(j, _)| j)
            .find(|&j| !body[..j].ends_with(char::is_whitespace))?;

        let gap = body[..end].trim();
        let before = &line[copied_until..pos];
        question.push_str(before);
        full_sentence.push_str(before);
        question.push_str("[...]");

        if in_math {
            answers.push(format!("${gap}$"));
            full_sentence.push_str(gap);
        } else {
            answers.push(gap.to_string());
            full_sentence.push_str(&format!("**{gap}**"));
        }

        copied_until = pos + 2 + end + 2;
        Some(2 + end + 2)
    });

    if answers.is_empty() {
        return None;
    }

    question.push_str(&line[copied_until..]);
    full_sentence.push_str(&line[copied_until..]);

    Some(FlashCard {
        question: question.trim().to_string(),
        answer: format!(
            "Answer: {}\n\nFull sentence:\n{}",
            answers.join(", "),
            full_sentence.trim()
        ),
        kind: CardKind::Cloze,
    })
}
