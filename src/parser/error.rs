use std::range::Range;

#[derive(Debug, Clone)]
pub enum ParseErrorKind {
    ExpectedToken { expected: String },
    UnexpectedToken { found: String },
    UnexpectedEndOfInput,
    InvalidNumber,
}

#[derive(Debug, Clone)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub span: Range<usize>,
}

pub type ParseResult<T> = Result<T, ParseError>;
