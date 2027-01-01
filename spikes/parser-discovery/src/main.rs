//! Spike: dump the AST of an .as / .mxml file as JSON, plus diagnostics.
//! Usage: cargo run -- samples/01-class.as
use mxmlextrema_as3parser::compilation_unit::CompilationUnit;
use mxmlextrema_as3parser::parser::{ParserFacade, ParserOptions};

fn main() {
    let path = std::env::args().nth(1).expect("usage: parser-discovery <file>");
    let text = std::fs::read_to_string(&path).expect("read file");
    let cu = CompilationUnit::new(Some(path.clone()), text);
    let facade = ParserFacade(&cu, ParserOptions::default());
    if path.ends_with(".mxml") {
        println!("{}", serde_json::to_string_pretty(&*facade.parse_mxml()).unwrap());
    } else {
        println!("{}", serde_json::to_string_pretty(&*facade.parse_program()).unwrap());
    }
    for d in cu.diagnostics() {
        eprintln!("DIAG: {}", d.format_english());
    }
}
