pub mod analyzer;
pub mod detector;
pub mod formatter;
pub mod model;
pub mod reporter;
pub mod rules;
pub mod scanner;
pub mod source_parser;
pub mod trace;
pub mod util;

pub use analyzer::{AnalysisOptions, analyze};
pub use model::{Confidence, Report, ShellKind, ShellMode};
