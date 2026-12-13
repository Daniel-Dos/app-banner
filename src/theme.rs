//! Colors, themes and terminal color detection.

use std::env;
use std::io::IsTerminal;

/// ANSI escape sequence that resets all attributes.
pub(crate) const RESET: &str = "\x1b[0m";

/// A terminal foreground color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    /// Standard black.
    Black,
    /// Standard red.
    Red,
    /// Standard green.
    Green,
    /// Standard yellow.
    Yellow,
    /// Standard blue.
    Blue,
    /// Standard magenta.
    Magenta,
    /// Standard cyan.
    Cyan,
    /// Standard white.
    White,
    /// Bright black, usually rendered as gray.
    BrightBlack,
    /// Bright red.
    BrightRed,
    /// Bright green.
    BrightGreen,
    /// Bright yellow.
    BrightYellow,
    /// Bright blue.
    BrightBlue,
    /// Bright magenta.
    BrightMagenta,
    /// Bright cyan.
    BrightCyan,
    /// Bright white.
    BrightWhite,
    /// Entry of the 256-color palette, as in `\x1b[38;5;<n>m`.
    Ansi256(u8),
    /// 24-bit truecolor, as in `\x1b[38;2;<r>;<g>;<b>m`.
    Rgb(u8, u8, u8),
}

impl Color {
    /// Returns the ANSI escape sequence that selects this color as foreground.
    pub fn fg_prefix(self) -> String {
        match self {
            Color::Black => "\x1b[30m".to_string(),
            Color::Red => "\x1b[31m".to_string(),
            Color::Green => "\x1b[32m".to_string(),
            Color::Yellow => "\x1b[33m".to_string(),
            Color::Blue => "\x1b[34m".to_string(),
            Color::Magenta => "\x1b[35m".to_string(),
            Color::Cyan => "\x1b[36m".to_string(),
            Color::White => "\x1b[37m".to_string(),
            Color::BrightBlack => "\x1b[90m".to_string(),
            Color::BrightRed => "\x1b[91m".to_string(),
            Color::BrightGreen => "\x1b[92m".to_string(),
            Color::BrightYellow => "\x1b[93m".to_string(),
            Color::BrightBlue => "\x1b[94m".to_string(),
            Color::BrightMagenta => "\x1b[95m".to_string(),
            Color::BrightCyan => "\x1b[96m".to_string(),
            Color::BrightWhite => "\x1b[97m".to_string(),
            Color::Ansi256(index) => format!("\x1b[38;5;{index}m"),
            Color::Rgb(r, g, b) => format!("\x1b[38;2;{r};{g};{b}m"),
        }
    }
}

/// Color pair used to paint a banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Color used for the art and the project name.
    pub accent: Color,
    /// Color used for the version, description and authors.
    pub dim: Color,
}

impl Theme {
    /// Creates a theme from an accent and a dim color.
    pub const fn new(accent: Color, dim: Color) -> Self {
        Self { accent, dim }
    }
}

impl Default for Theme {
    /// Orange art on gray metadata, the classic Spring Boot look.
    fn default() -> Self {
        Self {
            accent: Color::Ansi256(208),
            dim: Color::BrightBlack,
        }
    }
}

/// When to emit ANSI colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorChoice {
    /// Color only when stdout is a terminal and the environment does not opt
    /// out via `NO_COLOR` or `CLICOLOR=0`.
    #[default]
    Auto,
    /// Always emit colors, even when redirected to a file or pipe.
    Always,
    /// Never emit colors.
    Never,
}

/// Resolves a [`ColorChoice`] against the current process environment.
///
/// `is_tty` tells whether standard output is a terminal. The `NO_COLOR`
/// (see <https://no-color.org>) and `CLICOLOR` conventions are honored; setting
/// `CLICOLOR_FORCE` or `FORCE_COLOR` to any value other than `0` forces colors
/// even for [`ColorChoice::Auto`].
pub(crate) fn color_enabled(choice: ColorChoice, is_tty: bool) -> bool {
    match choice {
        ColorChoice::Always => true,
        ColorChoice::Never => false,
        ColorChoice::Auto => decide(
            is_tty,
            env::var_os("NO_COLOR").is_some(),
            env::var("CLICOLOR").ok().as_deref(),
            force_requested(),
        ),
    }
}

fn force_requested() -> bool {
    ["CLICOLOR_FORCE", "FORCE_COLOR"]
        .iter()
        .filter_map(|key| env::var(key).ok())
        .any(|value| value != "0")
}

fn decide(is_tty: bool, no_color: bool, clicolor: Option<&str>, force: bool) -> bool {
    if force {
        return true;
    }
    if no_color {
        return false;
    }
    if clicolor == Some("0") {
        return false;
    }
    is_tty
}

/// Reports whether standard output is attached to a terminal.
pub(crate) fn stdout_is_tty() -> bool {
    std::io::stdout().is_terminal()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_colors_only_on_terminals() {
        assert!(decide(true, false, None, false));
        assert!(!decide(false, false, None, false));
    }

    #[test]
    fn no_color_wins_over_terminal() {
        assert!(!decide(true, true, None, false));
    }

    #[test]
    fn clicolor_zero_disables_colors() {
        assert!(!decide(true, false, Some("0"), false));
        assert!(decide(true, false, Some("1"), false));
    }

    #[test]
    fn force_wins_over_everything() {
        assert!(decide(false, true, Some("0"), true));
    }

    #[test]
    fn explicit_choices_bypass_detection() {
        assert!(color_enabled(ColorChoice::Always, false));
        assert!(!color_enabled(ColorChoice::Never, true));
    }

    #[test]
    fn rgb_prefix_is_truecolor() {
        assert_eq!(Color::Rgb(1, 2, 3).fg_prefix(), "\x1b[38;2;1;2;3m");
        assert_eq!(Color::Ansi256(208).fg_prefix(), "\x1b[38;5;208m");
    }
}
