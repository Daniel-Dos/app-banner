//! Startup banners for command-line applications.
//!
//! A zero-dependency, Spring Boot style banner that greets your users with the
//! name, version and description of your program.
//!
//! The art is generated at runtime from the project name, so there is no asset
//! file, no embedded font parser and no build step: a package named
//! `minha-cli` renders as block letters spelling `MINHA-CLI`.
//!
//! # Quick start
//!
//! ```no_run
//! app_banner::print_banner!();
//! ```
//!
//! [`print_banner!`] expands `CARGO_PKG_NAME`, `CARGO_PKG_VERSION`,
//! `CARGO_PKG_DESCRIPTION` and `CARGO_PKG_AUTHORS` **in the calling crate**, so
//! the metadata always describes your application, never this library.
//!
//! Need the text without printing it? Use [`banner_string!`].
//!
//! # Custom banners
//!
//! [`Banner`] gives you full control: title, version, description, authors,
//! colors and the art itself.
//!
//! ```
//! use app_banner::{Banner, Color, ColorChoice, Theme};
//!
//! let text = Banner::new("minha-cli")
//!     .version("1.2.3")
//!     .description("Faz coisas úteis")
//!     .authors("Daniel Dias")
//!     .theme(Theme::new(Color::Rgb(255, 140, 0), Color::BrightBlack))
//!     .color_choice(ColorChoice::Never)
//!     .render();
//!
//! assert!(text.contains("minha-cli · v1.2.3"));
//! ```
//!
//! Supply your own ASCII art with [`Banner::art`], or drop the art entirely
//! with [`Banner::no_art`].
//!
//! # Colors
//!
//! By default (`ColorChoice::Auto`) colors are emitted only when standard
//! output is a terminal. The usual conventions are honored:
//!
//! - `NO_COLOR` set (to any value) disables colors, see <https://no-color.org>.
//! - `CLICOLOR=0` disables colors.
//! - `CLICOLOR_FORCE` or `FORCE_COLOR` set to anything but `0` forces colors.
//!
//! # Features
//!
//! None. This crate depends only on the standard library and supports Rust
//! 1.70 and newer.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

mod art;
mod banner;
mod font;
mod macros;
mod theme;

pub use banner::Banner;
pub use theme::{Color, ColorChoice, Theme};
