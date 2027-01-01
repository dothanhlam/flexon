//! Thin wrapper over `mxmlextrema-as3parser`.
//!
//! Every other crate goes through this one, so the (nightly-only) parser
//! dependency stays in a single place.

use mxmlextrema_as3parser::compilation_unit::CompilationUnit;
use mxmlextrema_as3parser::parser::{ParserFacade, ParserOptions};

/// Parses AS3 source and returns the diagnostics as English messages.
///
/// An empty vector means the source parsed without errors or warnings.
/// Stub: the real API (returning the AST) comes with the codegen work.
pub fn check_as3(file_path: &str, source: &str) -> Vec<String> {
    let unit = CompilationUnit::new(Some(file_path.to_owned()), source.to_owned());
    let _program = ParserFacade(&unit, ParserOptions::default()).parse_program();
    unit.diagnostics()
        .iter()
        .map(|d| d.format_english())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::check_as3;

    #[test]
    fn valid_class_has_no_diagnostics() {
        assert!(check_as3("A.as", "package { public class A {} }").is_empty());
    }

    #[test]
    fn invalid_source_reports_diagnostics() {
        assert!(!check_as3("A.as", "package { public class A { ").is_empty());
    }
}
