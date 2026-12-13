//! Turns a project title into ASCII art.
//!
//! The art is generated at runtime from the embedded font in [`crate::font`],
//! so no asset file, font parser or build step is required.

use crate::font;

/// Widest art, in terminal columns, that the renderer is willing to produce.
///
/// Wider titles fall back to [`render_boxed`] so a banner never wraps awkwardly
/// in an 80-column terminal.
pub(crate) const MAX_ART_WIDTH: usize = 100;

/// Number of blank columns inserted between two glyphs.
const GAP: usize = 1;

/// Renders `title` as block letters.
///
/// Returns `None` when the title contains no supported characters or when the
/// resulting art would be wider than [`MAX_ART_WIDTH`].
pub(crate) fn render_title(title: &str) -> Option<String> {
    let mut rows = vec![String::new(); font::HEIGHT];
    let mut rendered = false;

    for ch in title.chars() {
        let Some(glyph) = font::glyph(ch) else {
            continue;
        };

        let width = glyph.iter().map(|line| line.chars().count()).max()?;

        for (row, line) in rows.iter_mut().zip(glyph.iter()) {
            row.push_str(line);
            let padding = width - line.chars().count();
            row.extend(std::iter::repeat(' ').take(padding + GAP));
        }

        rendered = true;
    }

    if !rendered {
        return None;
    }

    let mut lines: Vec<String> = rows.iter().map(|row| row.trim_end().to_string()).collect();

    while lines.first().is_some_and(|line| line.is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }

    if lines.is_empty() {
        return None;
    }

    let width = lines.iter().map(|line| line.chars().count()).max()?;
    if width > MAX_ART_WIDTH {
        return None;
    }

    Some(lines.join("\n"))
}

/// Renders `title` inside a simple box.
///
/// Used as a fallback when the block-letter art would be too wide. Titles that
/// do not fit even in a box are returned unchanged.
pub(crate) fn render_boxed(title: &str) -> String {
    let title = title.trim();
    let width = title.chars().count() + 4;

    if width > MAX_ART_WIDTH {
        return title.to_string();
    }

    let rule = "─".repeat(width - 2);
    format!("┌{rule}┐\n│ {title} │\n└{rule}┘")
}

/// Removes leading and trailing blank lines from a user supplied art block.
pub(crate) fn trim_block(text: &str) -> Option<String> {
    let mut lines: Vec<&str> = text.lines().collect();

    while lines.first().is_some_and(|line| line.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }

    if lines.is_empty() {
        return None;
    }

    Some(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_five_rows_for_ascii_titles() {
        let art = render_title("AB").expect("art should render");
        assert_eq!(art.lines().count(), font::HEIGHT);
    }

    #[test]
    fn is_case_insensitive() {
        assert_eq!(render_title("abc"), render_title("ABC"));
    }

    #[test]
    fn skips_unsupported_characters() {
        assert_eq!(render_title("Ação"), render_title("AO"));
    }

    #[test]
    fn returns_none_without_supported_characters() {
        assert!(render_title("çãé").is_none());
        assert!(render_title("   ").is_none());
    }

    #[test]
    fn falls_back_on_long_titles() {
        let long = "A".repeat(40);
        assert!(render_title(&long).is_none());
        assert!(render_boxed(&long).starts_with('┌'));
    }

    #[test]
    fn trims_blank_lines_from_custom_art() {
        let art = trim_block("\n\n  hello  \n\n\n").expect("art should survive trimming");
        assert_eq!(art, "  hello  ");
        assert!(trim_block("\n  \n").is_none());
    }
}
