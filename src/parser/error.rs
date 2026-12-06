use std::range::Range;

#[allow(dead_code, unused)]
#[derive(Debug, Clone)]
pub enum ParseErrorKind {
    ExpectedToken { expected: String },
    UnexpectedToken { found: String },
    UnexpectedEndOfInput,
    InvalidNumber,
}

#[allow(dead_code, unused)]
#[derive(Debug, Clone)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub span: Range<usize>,
}

pub type ParseResult<T> = Result<T, ParseError>;
