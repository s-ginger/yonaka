mod tokens;
use crate::lexer::tokens::Token;

pub struct Lexer {
    src: String,
    pos: usize,
}

impl Lexer {
    pub fn new(src: String) -> Self {
        return Self { src, pos: 0 };
    }

    pub fn advance(&mut self) {
        if let Some(ch) = self.src[self.pos..].chars().next() {
            self.pos += ch.len_utf8();
        }
    }

    pub fn peek(&self) -> char {
        self.src[self.pos..].chars().next().unwrap_or('\0')
    }

    pub fn peek_next(&self) -> char {
        self.src[self.pos..].chars().nth(1).unwrap_or('\0')
    }

    pub fn next_token(&mut self) -> Option<Token> {
        while self.peek().is_whitespace() {
            self.advance();
        }

        let start = self.pos;

        if self.peek() == '\\' {
            self.advance();

            return Some(Token {
                kind: tokens::TokenKind::BACKSLASH,
                pos: (start..self.pos).into(),
            });
        }

        return None;
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::Token;
    use crate::lexer::tokens::TokenKind;

    use super::*;

    #[test]
    fn lexer_test() {
        let source = String::from("\\\\");
        let mut lexer = Lexer::new(source);
        assert_eq!(
            lexer.next_token(),
            Some(Token {
                kind: TokenKind::BACKSLASH,
                pos: (0..1).into(),
            })
        );
        assert_eq!(
            lexer.next_token(),
            Some(Token {
                kind: TokenKind::BACKSLASH,
                pos: (1..2).into(),
            })
        );
    }
}
