//! Exercises the public rendering API, the way a downstream crate would.

use app_banner::{Banner, Color, ColorChoice, Theme};

#[test]
fn plain_render_has_no_ansi() {
    let text = Banner::new("demo-app")
        .version("0.1.0")
        .description("A demo")
        .render_plain();
    assert!(!text.contains('\x1b'));
}

#[test]
fn render_contains_title_and_metadata() {
    let text = Banner::new("demo-app")
        .version("0.1.0")
        .description("A demo")
        .render_plain();
    assert!(text.contains("demo-app · v0.1.0"));
    assert!(text.contains("A demo"));
}

#[test]
fn art_is_drawn_for_ascii_titles() {
    let text = Banner::new("AB").render_plain();
    assert!(text.contains('█'));
}

#[test]
fn custom_theme_and_forced_color_are_applied() {
    let text = Banner::new("demo")
        .version("1.0.0")
        .theme(Theme::new(Color::Cyan, Color::BrightBlack))
        .color_choice(ColorChoice::Always)
        .tty(false)
        .render();
    assert!(text.contains("\x1b[36m"));
    assert!(text.contains("\x1b[90m"));
}

#[test]
fn print_to_writes_the_banner() {
    let mut buffer = Vec::new();
    Banner::new("demo")
        .color_choice(ColorChoice::Never)
        .print_to(&mut buffer)
        .expect("writing to a Vec cannot fail");
    assert!(String::from_utf8(buffer)
        .expect("banner is valid utf-8")
        .contains("demo"));
}

#[test]
fn custom_art_is_used_verbatim() {
    let text = Banner::new("demo")
        .art(include_str!("fixtures/art.txt"))
        .render_plain();
    assert!(text.starts_with(">>> DEMO <<<\n"));
}
