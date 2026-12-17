use std::fmt::Display;

use crate::internal::tokenize::Span;

#[derive(Debug)]
pub enum Error<'src> {
    ParseError { msg: &'src str, span: Span<'src> },
    EnvironmentError(String),
    GlobalError(String),
}

impl Display for Error<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EnvironmentError(s) => {
                write!(f, "Environment => {}", s)
            }
            Self::ParseError { msg, span } => {
                let (row, col) = span.to_line();
                let segment = span.to_line_segment(row);
                writeln!(f, "Error parsing on line {}:{}", row, col)?;
                writeln!(f, "{}", segment.trim_end())?;
                writeln!(f, "{}^ Error encountered here", " ".repeat(col - 1))?;
                write!(f, "Error: {}", msg)
            }
            Self::GlobalError(s) => {
                write!(f, "Global => {}", s)
            }
        }
    }
}
impl<'src> Error<'src> {
    pub fn parser(msg: &'src str, span: Span<'src>) -> Self {
        return Self::ParseError { msg, span };
    }
    pub fn environment(msg: String) -> Self {
        return Self::EnvironmentError(msg);
    }
    pub fn global(msg: String) -> Self {
        return Self::GlobalError(msg);
    }
}

impl std::error::Error for Error<'_> {}
