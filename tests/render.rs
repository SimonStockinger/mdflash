use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

use mdflash::app::App;
use mdflash::rendering::views::render;
use mdflash::theme::Theme;

fn background_colors(theme: &Theme) -> Vec<Color> {
    let app = App::open("test_directory".as_ref(), false).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
    terminal.draw(|f| render(f, &app, theme)).unwrap();
    let buffer = terminal.backend().buffer().clone();
    buffer.content().iter().map(|cell| cell.bg).collect()
}

#[test]
fn default_fills_the_whole_screen_with_dark_grey() {
    let bgs = background_colors(&Theme::new(false, false));
    // Everything except the reversed selection keeps the dark grey background.
    let grey = bgs.iter().filter(|&&bg| bg == Color::Indexed(235)).count();
    assert!(grey > bgs.len() * 9 / 10, "{grey} of {}", bgs.len());
    assert!(!bgs.contains(&Color::Reset));
}

#[test]
fn transparent_leaves_the_background_untouched() {
    let bgs = background_colors(&Theme::new(true, true));
    assert!(!bgs.contains(&Color::Indexed(235)));
}
