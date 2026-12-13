//! Macros that read the metadata of the calling crate.

/// Prints a startup banner for the calling crate.
///
/// The macro expands `CARGO_PKG_NAME`, `CARGO_PKG_VERSION`,
/// `CARGO_PKG_DESCRIPTION` and `CARGO_PKG_AUTHORS` at the call site, so the
/// values describe your application, not this library.
///
/// An optional expression overrides the title.
///
/// ```no_run
/// // Uses the package name.
/// app_banner::print_banner!();
///
/// // Uses a custom title.
/// app_banner::print_banner!("minha-cli");
/// ```
#[macro_export]
macro_rules! print_banner {
    () => {
        $crate::Banner::new(::core::env!("CARGO_PKG_NAME"))
            .version(::core::env!("CARGO_PKG_VERSION"))
            .description(::core::env!("CARGO_PKG_DESCRIPTION"))
            .authors(::core::env!("CARGO_PKG_AUTHORS"))
            .print()
    };
    ($title:expr) => {
        $crate::Banner::new($title)
            .version(::core::env!("CARGO_PKG_VERSION"))
            .description(::core::env!("CARGO_PKG_DESCRIPTION"))
            .authors(::core::env!("CARGO_PKG_AUTHORS"))
            .print()
    };
}

/// Returns a startup banner for the calling crate as a [`String`].
///
/// Behaves like [`print_banner!`] but does not write to standard output, which
/// makes it useful for tests, logs and bug reports.
///
/// ```no_run
/// let text = app_banner::banner_string!();
/// assert!(text.contains(env!("CARGO_PKG_NAME")));
/// ```
#[macro_export]
macro_rules! banner_string {
    () => {
        $crate::Banner::new(::core::env!("CARGO_PKG_NAME"))
            .version(::core::env!("CARGO_PKG_VERSION"))
            .description(::core::env!("CARGO_PKG_DESCRIPTION"))
            .authors(::core::env!("CARGO_PKG_AUTHORS"))
            .render()
    };
    ($title:expr) => {
        $crate::Banner::new($title)
            .version(::core::env!("CARGO_PKG_VERSION"))
            .description(::core::env!("CARGO_PKG_DESCRIPTION"))
            .authors(::core::env!("CARGO_PKG_AUTHORS"))
            .render()
    };
}
