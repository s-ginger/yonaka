use core::range::Range;


#[derive(Debug, PartialEq)]
pub enum TokenKind {
    IDENT,
    INT,
    FLOAT,

    ASSIGN,

    BACKSLASH,
    ARROW,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub pos: Range<usize>,
}
