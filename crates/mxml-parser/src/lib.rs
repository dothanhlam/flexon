//! MXML layer. The parser crate already parses MXML; this crate adds
//! binding-expression parsing and validation on top (Track C).

/// Crate name, used until the real API exists.
pub fn crate_name() -> &'static str {
    "mxml-parser"
}
