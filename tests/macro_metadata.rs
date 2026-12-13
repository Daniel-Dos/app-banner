//! The macros must read the metadata of the calling crate.

#[test]
fn macro_uses_call_site_metadata() {
    let text = app_banner::banner_string!();

    assert!(
        text.contains(env!("CARGO_PKG_NAME")),
        "banner must show the calling crate name, got:\n{text}"
    );
    assert!(
        text.contains(env!("CARGO_PKG_VERSION")),
        "banner must show the calling crate version, got:\n{text}"
    );
}

#[test]
fn macro_accepts_a_custom_title() {
    let text = app_banner::banner_string!("custom-title");
    assert!(text.contains("custom-title"));
}

#[test]
fn print_macro_does_not_panic() {
    // Redirected output is not a terminal, so this stays uncolored and cheap.
    app_banner::print_banner!();
}
