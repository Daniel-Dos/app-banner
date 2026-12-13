//! The [`Banner`] type and its builder methods.

use std::fmt;
use std::io::{self, Write};

use crate::art;
use crate::theme::{color_enabled, ColorChoice, Theme, RESET};

/// Where the art shown above the metadata comes from.
#[derive(Debug, Clone)]
enum ArtSource {
    /// Generated at runtime from the title.
    Auto,
    /// Supplied by the caller.
    Custom(String),
    /// No art at all.
    None,
}

/// A startup banner.
///
/// Build one with [`Banner::new`], customize it with the chained methods and
/// finish with [`Banner::print`] or [`Banner::render`].
///
/// ```
/// use app_banner::{Banner, Color, Theme};
///
/// let banner = Banner::new("minha-cli")
///     .version("1.0.0")
///     .description("Faz coisas úteis")
///     .theme(Theme::new(Color::Cyan, Color::BrightBlack));
///
/// assert!(banner.render_plain().contains("minha-cli"));
/// ```
#[derive(Debug, Clone)]
pub struct Banner {
    title: String,
    version: Option<String>,
    description: Option<String>,
    authors: Option<String>,
    art: ArtSource,
    theme: Theme,
    color_choice: ColorChoice,
    tty: Option<bool>,
}

impl Banner {
    /// Starts a banner with the given title.
    ///
    /// The title is drawn as block letters and repeated in the metadata line,
    /// exactly like `:: Spring Boot :: (v3.2.0)`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            version: None,
            description: None,
            authors: None,
            art: ArtSource::Auto,
            theme: Theme::default(),
            color_choice: ColorChoice::default(),
            tty: None,
        }
    }

    /// Sets the version shown next to the title.
    ///
    /// Empty or blank values are ignored.
    #[must_use]
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = non_empty(version);
        self
    }

    /// Sets a description printed below the title.
    ///
    /// Empty or blank values are ignored.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = non_empty(description);
        self
    }

    /// Sets the authors printed below the title.
    ///
    /// `CARGO_PKG_AUTHORS` separates entries with `:`, which is rendered as
    /// `, `. Empty or blank values are ignored.
    #[must_use]
    pub fn authors(mut self, authors: impl Into<String>) -> Self {
        let authors = normalize_authors(&authors.into());
        self.authors = non_empty(authors);
        self
    }

    /// Replaces the generated art with a custom block of text.
    ///
    /// Leading and trailing blank lines are removed, so passing the result of
    /// `include_str!` works as expected. Empty input disables the art.
    #[must_use]
    pub fn art(mut self, art: impl Into<String>) -> Self {
        self.art = match art::trim_block(&art.into()) {
            Some(art) => ArtSource::Custom(art),
            None => ArtSource::None,
        };
        self
    }

    /// Draws the banner without any art, only the metadata lines.
    #[must_use]
    pub fn no_art(mut self) -> Self {
        self.art = ArtSource::None;
        self
    }

    /// Sets the color pair used to paint the banner.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Sets when colors should be emitted.
    #[must_use]
    pub fn color_choice(mut self, choice: ColorChoice) -> Self {
        self.color_choice = choice;
        self
    }

    /// Overrides terminal detection.
    ///
    /// Useful for tests and for programs that know where their output goes.
    /// When unset, `std::io::stdout().is_terminal()` decides.
    #[must_use]
    pub fn tty(mut self, is_tty: bool) -> Self {
        self.tty = Some(is_tty);
        self
    }

    /// Renders the banner, including ANSI colors when [`ColorChoice`] allows.
    pub fn render(&self) -> String {
        let is_tty = self.tty.unwrap_or_else(crate::theme::stdout_is_tty);
        self.render_with(color_enabled(self.color_choice, is_tty))
    }

    /// Renders the banner without any ANSI escape sequences.
    pub fn render_plain(&self) -> String {
        self.render_with(false)
    }

    /// Renders the banner to standard output.
    ///
    /// Write errors, including a closed pipe (`| head`), are ignored on
    /// purpose: a decorative banner must never crash the program that prints it.
    pub fn print(&self) {
        let rendered = self.render();
        let stdout = io::stdout();
        let mut out = stdout.lock();
        let _ = out.write_all(rendered.as_bytes());
        let _ = out.flush();
    }

    /// Renders the banner into any [`Write`] sink.
    ///
    /// # Errors
    ///
    /// Propagates any I/O error returned by `sink`.
    pub fn print_to(&self, sink: &mut impl Write) -> io::Result<()> {
        sink.write_all(self.render().as_bytes())
    }

    fn render_with(&self, color: bool) -> String {
        let mut out = String::new();

        let accent = if color {
            self.theme.accent.fg_prefix()
        } else {
            String::new()
        };
        let dim = if color {
            self.theme.dim.fg_prefix()
        } else {
            String::new()
        };
        let reset = if color { RESET } else { "" };

        if let Some(art) = self.art_text() {
            out.push_str(&accent);
            out.push_str(&art);
            out.push_str(reset);
            out.push('\n');
        }

        let title = self.title.trim();
        if !title.is_empty() {
            out.push_str(&accent);
            out.push_str(title);
            out.push_str(reset);

            let mut tail = String::new();
            if let Some(version) = &self.version {
                tail.push_str(" · v");
                tail.push_str(version);
            }
            if !tail.is_empty() {
                out.push_str(&dim);
                out.push_str(&tail);
                out.push_str(reset);
            }
            out.push('\n');
        }

        for line in [&self.description, &self.authors].into_iter().flatten() {
            out.push_str(&dim);
            out.push_str(line);
            out.push_str(reset);
            out.push('\n');
        }

        out
    }

    fn art_text(&self) -> Option<String> {
        match &self.art {
            ArtSource::None => None,
            ArtSource::Custom(art) => Some(art.clone()),
            ArtSource::Auto if self.title.trim().is_empty() => None,
            ArtSource::Auto => {
                art::render_title(&self.title).or_else(|| Some(art::render_boxed(&self.title)))
            }
        }
    }
}

impl fmt::Display for Banner {
    /// Formats the banner without colors, which keeps logs and reports clean.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render_plain())
    }
}

fn non_empty(value: impl Into<String>) -> Option<String> {
    let value = value.into();
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn normalize_authors(authors: &str) -> String {
    authors
        .split(':')
        .map(str::trim)
        .filter(|author| !author.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_title_and_version() {
        let rendered = Banner::new("minha-cli").version("1.2.3").render_plain();
        assert!(rendered.contains("minha-cli · v1.2.3"));
    }

    #[test]
    fn skips_blank_metadata_without_dangling_separators() {
        let rendered = Banner::new("app")
            .version("  ")
            .description("")
            .authors(":")
            .render_plain();
        assert!(!rendered.contains('·'));
        assert!(!rendered.contains('—'));
        assert!(!rendered.contains('—'));
    }

    #[test]
    fn plain_output_has_no_escape_sequences() {
        let rendered = Banner::new("app")
            .version("1.0.0")
            .description("desc")
            .authors("A <a@b.c>")
            .render_plain();
        assert!(!rendered.contains('\x1b'));
    }

    #[test]
    fn forced_color_emits_escapes() {
        let rendered = Banner::new("app")
            .color_choice(ColorChoice::Always)
            .tty(false)
            .render();
        assert!(rendered.contains('\x1b'));
        assert!(rendered.ends_with(&format!("{RESET}\n")));
    }

    #[test]
    fn never_color_respects_tty() {
        let rendered = Banner::new("app")
            .color_choice(ColorChoice::Never)
            .tty(true)
            .render();
        assert!(!rendered.contains('\x1b'));
    }

    #[test]
    fn auto_color_without_tty_is_plain() {
        let rendered = Banner::new("app").tty(false).render();
        assert!(!rendered.contains('\x1b'));
    }

    #[test]
    fn custom_art_replaces_generated_one() {
        let rendered = Banner::new("app").art("\n  == APP ==\n\n").render_plain();
        assert!(rendered.starts_with("  == APP ==\n"));
        assert!(!rendered.contains('█'));
    }

    #[test]
    fn no_art_starts_with_metadata() {
        let rendered = Banner::new("app").no_art().render_plain();
        assert!(rendered.starts_with("app\n"));
    }

    #[test]
    fn long_titles_fall_back_to_a_box() {
        let long = "a".repeat(60);
        let rendered = Banner::new(&long).no_art().render_plain();
        assert!(rendered.starts_with(&long));
        let with_art = Banner::new(&long).render_plain();
        assert!(with_art.starts_with('┌'));
    }

    #[test]
    fn accents_do_not_panic() {
        let rendered = Banner::new("ação").render_plain();
        assert!(rendered.contains("ação"));
    }

    #[test]
    fn authors_are_normalized() {
        let rendered = Banner::new("app")
            .no_art()
            .authors("A <a@b.c>:B <b@c.d>")
            .render_plain();
        assert!(rendered.contains("A <a@b.c>, B <b@c.d>"));
    }

    #[test]
    fn display_matches_plain_render() {
        let banner = Banner::new("app").version("1.0.0");
        assert_eq!(banner.to_string(), banner.render_plain());
    }

    #[test]
    fn output_ends_with_a_single_newline() {
        let rendered = Banner::new("app").version("1.0.0").render_plain();
        assert!(rendered.ends_with('\n'));
        assert!(!rendered.ends_with("\n\n"));
    }
}
