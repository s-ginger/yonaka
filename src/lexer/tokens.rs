use core::range::Range;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    EOF,

    IDENT,
    INT,
    FLOAT,

    ASSIGN,

    BACKSLASH,
    ARROW,

    UNKNOWN,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub pos: Range<usize>,
}
