use ratatui::style::{Color, Style};

use mdflash::theme::Theme;

#[test]
fn default_background_is_dark_grey() {
    for theme in [Theme::new(false, false), Theme::new(true, false)] {
        assert_eq!(theme.background.bg, Some(Color::Indexed(235)));
        assert!(theme.background.fg.is_some());
    }
}

#[test]
fn transparent_keeps_terminal_background() {
    for theme in [Theme::new(false, true), Theme::new(true, true)] {
        assert_eq!(theme.background, Style::default());
    }
}

#[test]
fn transparent_keeps_the_other_styles() {
    assert_eq!(Theme::new(true, true).code, Theme::colored().code);
    assert_eq!(Theme::new(false, true).muted, Theme::plain().muted);
}
