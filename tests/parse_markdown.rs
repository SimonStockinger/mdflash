use std::path::Path;

use mdflash::model::CardKind;
use mdflash::parsing::parse_markdown::*;
use mdflash::theme::Theme;
use ratatui::style::Modifier;
use ratatui::text::Line;

fn span_texts(line: &Line) -> Vec<String> {
    line.spans.iter().map(|s| s.content.to_string()).collect()
}

// --- Inline rendering ---------------------------------------------------

#[test]
fn emphasis() {
    let line = parse_markdown_line("a *i* **b** ***bi*** c", &Theme::plain());
    assert_eq!(span_texts(&line), ["a ", "i", " ", "b", " ", "bi", " c"]);
    assert!(line.spans[1].style.add_modifier.contains(Modifier::ITALIC));
    assert!(line.spans[3].style.add_modifier.contains(Modifier::BOLD));
}

#[test]
fn snake_case_is_not_italic() {
    let line = parse_markdown_line("use my_var_name here", &Theme::plain());
    assert_eq!(span_texts(&line), ["use my_var_name here"]);
}

#[test]
fn multiplication_is_not_italic() {
    let line = parse_markdown_line("2 * 3 * 4", &Theme::plain());
    assert_eq!(span_texts(&line), ["2 * 3 * 4"]);
}

#[test]
fn code_span_is_protected() {
    let line = parse_markdown_line("run `a_b * c` now", &Theme::plain());
    assert_eq!(span_texts(&line), ["run ", "a_b * c", " now"]);
}

#[test]
fn unclosed_code_is_literal() {
    let line = parse_markdown_line("a ` b", &Theme::plain());
    assert_eq!(span_texts(&line), ["a ` b"]);
}

#[test]
fn math_is_not_parsed_as_markdown() {
    let line = parse_markdown_line(r"Sum $a_i * b_i$ done", &Theme::plain());
    assert_eq!(span_texts(&line), ["Sum ", "aᵢ * bᵢ", " done"]);
}

#[test]
fn dollar_amounts_are_not_math() {
    assert_eq!(
        parse_markdown_line("costs $5 and $10", &Theme::plain()).to_string(),
        "costs $5 and $10"
    );
    assert_eq!(
        parse_markdown_line("a $ b $ c", &Theme::plain()).to_string(),
        "a $ b $ c"
    );
    assert_eq!(
        parse_markdown_line(r"price \$5", &Theme::plain()).to_string(),
        "price $5"
    );
    assert_eq!(
        parse_markdown_line("unclosed $x", &Theme::plain()).to_string(),
        "unclosed $x"
    );
}

#[test]
fn inline_and_single_line_block_math() {
    assert_eq!(
        parse_markdown_line(r"Let $x \in \mathbb{R}$.", &Theme::plain()).to_string(),
        "Let x ∈ ℝ."
    );
    assert_eq!(
        parse_markdown_line(r"$$\alpha$$", &Theme::plain()).to_string(),
        "α"
    );
}

#[test]
fn nested_code_in_bold() {
    let line = parse_markdown_line("**use `x`**", &Theme::colored());
    assert_eq!(span_texts(&line), ["use ", "x"]);
    assert!(line.spans[1].style.add_modifier.contains(Modifier::BOLD));
    assert_eq!(line.spans[1].style.fg, Theme::colored().code.fg);
}

#[test]
fn plain_theme_uses_no_colors() {
    let line = parse_markdown_line("`code` $x$ **b**", &Theme::plain());
    assert!(
        line.spans
            .iter()
            .all(|s| s.style.fg.is_none() && s.style.bg.is_none())
    );
}

#[test]
fn colored_theme_colors_code_and_math() {
    let theme = Theme::colored();
    let line = parse_markdown_line("`code` $x$", &theme);
    assert_eq!(line.spans[0].style.fg, theme.code.fg);
    assert_eq!(line.spans[2].style.fg, theme.math.fg);
    assert!(line.spans[0].style.fg.is_some());
}

#[test]
fn escapes() {
    let line = parse_markdown_line(r"\*not italic\*", &Theme::plain());
    assert_eq!(span_texts(&line), ["*not italic*"]);
}

#[test]
fn strikethrough() {
    let line = parse_markdown_line("a ~~b~~ c", &Theme::plain());
    assert_eq!(span_texts(&line), ["a ", "b", " c"]);
    assert!(
        line.spans[1]
            .style
            .add_modifier
            .contains(Modifier::CROSSED_OUT)
    );
}

#[test]
fn fenced_code_block() {
    let text = parse_markdown_to_text("before\n```rust\nlet x = *y;\n```\nafter", &Theme::plain());
    let lines: Vec<String> = text.lines.iter().map(|l| l.to_string()).collect();
    assert_eq!(lines, ["before", "let x = *y;", "after"]);
}

#[test]
fn multi_line_math_block() {
    let text = parse_markdown_to_text("$$\n\\alpha +\n\\beta\n$$", &Theme::plain());
    let lines: Vec<String> = text.lines.iter().map(|l| l.to_string()).collect();
    assert_eq!(lines, ["   α + β"]);
}

// --- Card parsing -------------------------------------------------------

#[test]
fn single_line_and_reversed() {
    let cards = parse_cards("Q1::A1\nTerm:::Def");
    assert_eq!(cards.len(), 3);
    assert_eq!(
        (cards[0].question.as_str(), cards[0].answer.as_str()),
        ("Q1", "A1")
    );
    assert_eq!(cards[0].kind, CardKind::SingleLine);
    assert_eq!(
        (cards[1].question.as_str(), cards[1].answer.as_str()),
        ("Term", "Def")
    );
    assert_eq!(
        (cards[2].question.as_str(), cards[2].answer.as_str()),
        ("Def", "Term")
    );
    assert_eq!(cards[2].kind, CardKind::Reversed);
}

#[test]
fn separator_inside_code_is_ignored() {
    let cards = parse_cards("What does `Vec::new()` return?::An empty vector");
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].question, "What does `Vec::new()` return?");
    assert_eq!(cards[0].answer, "An empty vector");
}

#[test]
fn separator_inside_math_is_ignored() {
    let cards = parse_cards("Ratio $a::b$?::yes");
    assert_eq!(cards[0].question, "Ratio $a::b$?");
}

#[test]
fn url_is_not_a_separator() {
    assert_eq!(find_card_separator("see https://example.com"), None);
}

#[test]
fn multi_line_card() {
    let body = "Question?\n?\n- one\n- two\n\nNext::card";
    let cards = parse_cards(body);
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].kind, CardKind::MultiLine);
    assert_eq!(cards[0].answer, "- one\n- two");
}

#[test]
fn multi_line_answer_keeps_code_with_separators() {
    let body = "How to create a vec?\n?\nUse `Vec::new()`:\n```rust\nlet v: Vec<i32> = Vec::new();\n```\nDone::card";
    let cards = parse_cards(body);
    assert_eq!(cards.len(), 2);
    assert_eq!(
        cards[0].answer,
        "Use `Vec::new()`:\n```rust\nlet v: Vec<i32> = Vec::new();\n```"
    );
}

#[test]
fn code_block_outside_cards_is_skipped() {
    let cards = parse_cards("```\nnot::a card\n```\nreal::card");
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].question, "real");
}

#[test]
fn cloze() {
    let card = make_cloze_card("==Mitochondria== are the powerhouses of the ==cell==.").unwrap();
    assert_eq!(card.question, "[...] are the powerhouses of the [...].");
    assert_eq!(
        card.answer,
        "Answer: Mitochondria, cell\n\nFull sentence:\n**Mitochondria** are the powerhouses of the **cell**."
    );
}

#[test]
fn cloze_with_spaces_inside() {
    let card = make_cloze_card("Ohm's Law is defined as: ==V = I * R==.").unwrap();
    assert_eq!(card.question, "Ohm's Law is defined as: [...].");
}

#[test]
fn cloze_inside_math() {
    let card = make_cloze_card(r"It holds: $\sum i = ==\frac{n}{2}==$.").unwrap();
    assert_eq!(card.question, r"It holds: $\sum i = [...]$.");
    assert!(card.answer.starts_with(r"Answer: $\frac{n}{2}$"));
}

#[test]
fn comparison_is_not_cloze() {
    assert!(!is_cloze_line("if a == b and b == c"));
    assert!(!is_cloze_line("check `a ==b==` in code"));
}

// --- Frontmatter --------------------------------------------------------

#[test]
fn frontmatter() {
    let content =
        "---\ndeck: \"My Deck\"\ntags:\n  - rust\n  - cs\ndate: 2026-01-01\n---\n\n# Title\nQ::A";
    let (meta, body) = strip_and_parse_frontmatter(content);
    assert_eq!(meta.deck_name.as_deref(), Some("My Deck"));
    assert_eq!(meta.tags, ["rust", "cs"]);
    assert_eq!(body, "# Title\nQ::A");
}

#[test]
fn deck_title_falls_back_to_file_name() {
    let deck = parse_markdown_deck(Path::new("dir/biology.md"), "Q::A");
    assert_eq!(deck.title, "biology");
    assert_eq!(deck.flashcards.len(), 1);
}

#[test]
fn test_deck_parses() {
    let content = include_str!("../test_directory/test.md");
    let deck = parse_markdown_deck(Path::new("test.md"), content);
    assert!(deck.flashcards.len() > 10);
    assert!(deck.flashcards.iter().any(|c| c.kind == CardKind::Cloze));
    assert!(
        deck.flashcards
            .iter()
            .any(|c| c.kind == CardKind::MultiLine)
    );
}
