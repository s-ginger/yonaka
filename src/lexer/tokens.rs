use core::range::Range;

#[allow(dead_code, unused)]
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    EOF,

    IDENT,
    INT,
    FLOAT,

    ASSIGN,

    PLUS,
    DASH,

    STAR,
    SLASH,

    BANG,

    LPAREN,
    RPAREN,

    BACKSLASH,
    ARROW,

    UNKNOWN,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub pos: Range<usize>,
}
