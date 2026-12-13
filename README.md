# app-banner

[![crates.io](https://img.shields.io/crates/v/app-banner.svg)](https://crates.io/crates/app-banner)
[![docs.rs](https://docs.rs/app-banner/badge.svg)](https://docs.rs/app-banner)
[![CI](https://github.com/Daniel-Dos/app-banner/actions/workflows/ci.yml/badge.svg)](https://github.com/Daniel-Dos/app-banner/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/app-banner.svg)](#license)

Zero-dependency startup banners for Rust command-line applications, in the
spirit of the Spring Boot banner.

The art is generated at runtime from your crate's name, so there is no asset
file, no font parser and no build step.

```
 ███  ████  ████      ████   ███  █   █ █   █ █████ ████
█   █ █   █ █   █     █   █ █   █ ██  █ ██  █ █     █   █
█████ ████  ████  ███ ████  █████ █ █ █ █ █ █ ████  ████
█   █ █     █         █   █ █   █ █  ██ █  ██ █     █  █
█   █ █     █         ████  █   █ █   █ █   █ █████ █   █
app-banner · v0.1.0
Zero-dependency startup banner for Rust CLI applications
Daniel Dias <8139890+Daniel-Dos@users.noreply.github.com>
```

## Installation

```toml
[dependencies]
app-banner = "0.1"
```

## Usage

The simplest option: one macro call, no arguments. It reads
`CARGO_PKG_NAME`, `CARGO_PKG_VERSION`, `CARGO_PKG_DESCRIPTION` and
`CARGO_PKG_AUTHORS` **from your crate**, so the banner always describes your
program, never this library.

```rust
fn main() {
    app_banner::print_banner!();
    // ... your program
}
```

Want the text without printing it — for logs, tests or bug reports?

```rust
let text = app_banner::banner_string!();
```

### Custom banners

```rust
use app_banner::{Banner, Color, ColorChoice, Theme};

Banner::new("minha-cli")
    .version(env!("CARGO_PKG_VERSION"))
    .description("Faz coisas úteis")
    .authors("Daniel Dias")
    .theme(Theme::new(Color::Rgb(255, 140, 0), Color::BrightBlack))
    .color_choice(ColorChoice::Always)
    .print();
```

| Method | Effect |
| --- | --- |
| `Banner::new(title)` | Sets the title drawn as block letters |
| `.version(v)` | Adds ` · v1.2.3` after the title |
| `.description(d)` | Adds a line below the title |
| `.authors(a)` | Adds an author line below the description |
| `.art(text)` | Replaces the generated art, e.g. `include_str!("../assets/banner.txt")` |
| `.no_art()` | Prints only the metadata lines |
| `.theme(theme)` | Sets the accent and dim colors |
| `.color_choice(choice)` | `Auto` (default), `Always` or `Never` |
| `.tty(bool)` | Overrides terminal detection |
| `.print()` / `.render()` | Writes to stdout / returns a `String` |
| `.render_plain()` | Returns a `String` without ANSI escapes |
| `.print_to(writer)` | Writes to any `impl std::io::Write` |

Empty metadata is skipped, so `CARGO_PKG_DESCRIPTION` being blank never leaves
a dangling separator behind.

### Colors

`ColorChoice::Auto`, the default, colors the banner only when stdout is a
terminal, and honors the usual conventions:

- `NO_COLOR` set to any value disables colors (<https://no-color.org>).
- `CLICOLOR=0` disables colors.
- `CLICOLOR_FORCE` or `FORCE_COLOR` set to anything but `0` forces colors.

### How the art is produced

Titles are upper-cased and looked up in an embedded 5-row block font covering
`A-Z`, `0-9`, space, `-`, `_`, `.`, `:` and `/`. Unsupported characters are
skipped, so `ação` renders as `AÇÃO`'s `AO` without panicking. Titles whose art
would exceed 100 columns fall back to a simple box, which keeps the banner
usable in narrow terminals.

## MSRV

Rust 1.70. The crate has no dependencies and forbids `unsafe`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
