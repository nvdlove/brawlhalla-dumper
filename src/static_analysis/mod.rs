pub mod abc;
pub mod analyzer;
pub mod as3_parser;
pub mod classifier;
pub mod identifier;
pub mod semantic_bridge;
pub mod swf;
pub mod verify;

pub use abc::{analyze_abc_file, analyze_swf_file, AbcDumpReport};
pub use analyzer::analyze_swf_scripts;
pub use as3_parser::{parse_as3_source, ParseError};
pub use identifier::discover;
pub use verify::verify_static;
