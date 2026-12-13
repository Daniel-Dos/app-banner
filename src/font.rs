//! Small embedded block font used to draw the banner title.
//!
//! Every glyph is [`HEIGHT`] rows tall. Rows within a glyph may have different
//! lengths; the renderer pads them to the widest row. Characters that are not
//! part of the font are skipped, so titles containing accents, emoji or
//! punctuation still render without panicking.

/// Height, in terminal rows, of every glyph in the embedded font.
pub(crate) const HEIGHT: usize = 5;

/// A single glyph: [`HEIGHT`] rows of block characters.
pub(crate) type Glyph = &'static [&'static str; HEIGHT];

const A: [&str; HEIGHT] = [" ███ ", "█   █", "█████", "█   █", "█   █"];
const B: [&str; HEIGHT] = ["████ ", "█   █", "████ ", "█   █", "████ "];
const C: [&str; HEIGHT] = [" ████", "█    ", "█    ", "█    ", " ████"];
const D: [&str; HEIGHT] = ["████ ", "█   █", "█   █", "█   █", "████ "];
const E: [&str; HEIGHT] = ["█████", "█    ", "████ ", "█    ", "█████"];
const F: [&str; HEIGHT] = ["█████", "█    ", "████ ", "█    ", "█    "];
const G: [&str; HEIGHT] = [" ████", "█    ", "█  ██", "█   █", " ███ "];
const H: [&str; HEIGHT] = ["█   █", "█   █", "█████", "█   █", "█   █"];
const I: [&str; HEIGHT] = ["███", " █ ", " █ ", " █ ", "███"];
const J: [&str; HEIGHT] = ["  ███", "   █ ", "   █ ", "█  █ ", " ██  "];
const K: [&str; HEIGHT] = ["█   █", "█  █ ", "███  ", "█  █ ", "█   █"];
const L: [&str; HEIGHT] = ["█    ", "█    ", "█    ", "█    ", "█████"];
const M: [&str; HEIGHT] = ["█   █", "██ ██", "█ █ █", "█   █", "█   █"];
const N: [&str; HEIGHT] = ["█   █", "██  █", "█ █ █", "█  ██", "█   █"];
const O: [&str; HEIGHT] = [" ███ ", "█   █", "█   █", "█   █", " ███ "];
const P: [&str; HEIGHT] = ["████ ", "█   █", "████ ", "█    ", "█    "];
const Q: [&str; HEIGHT] = [" ███ ", "█   █", "█   █", "█  █ ", " ██ █"];
const R: [&str; HEIGHT] = ["████ ", "█   █", "████ ", "█  █ ", "█   █"];
const S: [&str; HEIGHT] = [" ████", "█    ", " ███ ", "    █", "████ "];
const T: [&str; HEIGHT] = ["█████", "  █  ", "  █  ", "  █  ", "  █  "];
const U: [&str; HEIGHT] = ["█   █", "█   █", "█   █", "█   █", " ███ "];
const V: [&str; HEIGHT] = ["█   █", "█   █", "█   █", " █ █ ", "  █  "];
const W: [&str; HEIGHT] = ["█   █", "█   █", "█ █ █", "██ ██", "█   █"];
const X: [&str; HEIGHT] = ["█   █", " █ █ ", "  █  ", " █ █ ", "█   █"];
const Y: [&str; HEIGHT] = ["█   █", " █ █ ", "  █  ", "  █  ", "  █  "];
const Z: [&str; HEIGHT] = ["█████", "   █ ", "  █  ", " █   ", "█████"];

const ZERO: [&str; HEIGHT] = [" ███ ", "█  ██", "█ █ █", "██  █", " ███ "];
const ONE: [&str; HEIGHT] = [" █ ", "██ ", " █ ", " █ ", "███"];
const TWO: [&str; HEIGHT] = [" ███ ", "█   █", "  ██ ", " █   ", "█████"];
const THREE: [&str; HEIGHT] = ["████ ", "    █", " ███ ", "    █", "████ "];
const FOUR: [&str; HEIGHT] = ["█  █ ", "█  █ ", "█████", "   █ ", "   █ "];
const FIVE: [&str; HEIGHT] = ["█████", "█    ", "████ ", "    █", "████ "];
const SIX: [&str; HEIGHT] = [" ███ ", "█    ", "████ ", "█   █", " ███ "];
const SEVEN: [&str; HEIGHT] = ["█████", "   █ ", "  █  ", " █   ", "█    "];
const EIGHT: [&str; HEIGHT] = [" ███ ", "█   █", " ███ ", "█   █", " ███ "];
const NINE: [&str; HEIGHT] = [" ███ ", "█   █", " ████", "    █", " ███ "];

const SPACE: [&str; HEIGHT] = ["  ", "  ", "  ", "  ", "  "];
const HYPHEN: [&str; HEIGHT] = ["   ", "   ", "███", "   ", "   "];
const UNDERSCORE: [&str; HEIGHT] = ["   ", "   ", "   ", "   ", "███"];
const DOT: [&str; HEIGHT] = [" ", " ", " ", " ", "█"];
const COLON: [&str; HEIGHT] = [" ", "█", " ", "█", " "];
const SLASH: [&str; HEIGHT] = ["   █", "  █ ", " █  ", "█   ", "    "];

/// Looks up the glyph for `c`, upper-casing ASCII first.
///
/// Returns `None` for characters outside the embedded font.
pub(crate) fn glyph(c: char) -> Option<Glyph> {
    let glyph: Glyph = match c.to_ascii_uppercase() {
        'A' => &A,
        'B' => &B,
        'C' => &C,
        'D' => &D,
        'E' => &E,
        'F' => &F,
        'G' => &G,
        'H' => &H,
        'I' => &I,
        'J' => &J,
        'K' => &K,
        'L' => &L,
        'M' => &M,
        'N' => &N,
        'O' => &O,
        'P' => &P,
        'Q' => &Q,
        'R' => &R,
        'S' => &S,
        'T' => &T,
        'U' => &U,
        'V' => &V,
        'W' => &W,
        'X' => &X,
        'Y' => &Y,
        'Z' => &Z,
        '0' => &ZERO,
        '1' => &ONE,
        '2' => &TWO,
        '3' => &THREE,
        '4' => &FOUR,
        '5' => &FIVE,
        '6' => &SIX,
        '7' => &SEVEN,
        '8' => &EIGHT,
        '9' => &NINE,
        ' ' => &SPACE,
        '-' => &HYPHEN,
        '_' => &UNDERSCORE,
        '.' => &DOT,
        ':' => &COLON,
        '/' => &SLASH,
        _ => return None,
    };
    Some(glyph)
}
