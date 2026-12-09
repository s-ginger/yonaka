use core::range::Range;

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

    EQ,
    NEQ,
    GTEQ,
    LTEQ,
    GT,
    LT,

    BANG,

    LPAREN,
    RPAREN,

    BACKSLASH,
    ARROW,
    #[allow(dead_code)]
    UNKNOWN,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub pos: Range<usize>,
}
