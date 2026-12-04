mod tokens;
use crate::lexer::tokens::Token;

#[allow(dead_code, unused)]
pub struct Lexer {
    src: String,
    pos: usize,
}

#[allow(dead_code, unused)]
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

    fn next_token(&mut self) -> Option<Token> {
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

        if self.peek() == '=' {
            self.advance();

            return Some(Token {
                kind: tokens::TokenKind::ASSIGN,
                pos: (start..self.pos).into(),
            });
        }

        if self.peek() == '-' {
            self.advance();

            if self.peek() == '>' {
                self.advance();
                return Some(Token {
                    kind: tokens::TokenKind::ARROW,
                    pos: (start..self.pos).into(),
                });
            }
        }

        if char::is_alphabetic(self.peek()) {
            while char::is_alphabetic(self.peek()) {
                self.advance();
            }

            return Some(Token {
                kind: tokens::TokenKind::IDENT,
                pos: (start..self.pos).into(),
            });
        }

        if self.peek().is_ascii_digit() {
            while self.peek().is_ascii_digit() {
                self.advance();
            }

            let mut kind = tokens::TokenKind::INT;

            if self.peek() == '.' {
                self.advance();

                while self.peek().is_ascii_digit() {
                    self.advance();
                }

                kind = tokens::TokenKind::FLOAT;
            }

            return Some(Token {
                kind,
                pos: (start..self.pos).into(),
            });
        }

        return None;
    }
}

impl Iterator for Lexer {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}


#[cfg(test)]
mod tests {
    use crate::lexer::Token;
    use crate::lexer::tokens::TokenKind;

    use super::*;

    #[test]
    fn lexer_test() {
        let source = String::from("\\\\id->12->0.12=");
        let mut lexer = Lexer::new(source);
        assert_eq!(
            lexer.next(),
            Some(Token {
                kind: TokenKind::BACKSLASH,
                pos: (0..1).into(),
            })
        );
        assert_eq!(
            lexer.next(),
            Some(Token {
                kind: TokenKind::BACKSLASH,
                pos: (1..2).into(),
            })
        );
        assert_eq!(
            lexer.next(),
            Some(Token {
                kind: TokenKind::IDENT,
                pos: (2..4).into(),
            })
        );
        assert_eq!(
            lexer.next(),
            Some(Token {
                kind: TokenKind::ARROW,
                pos: (4..6).into(),
            })
        );
        assert_eq!(
            lexer.next(),
            Some(Token {
                kind: TokenKind::INT,
                pos: (6..8).into(),
            })
        );
        lexer.next();
        assert_eq!(
            lexer.next(),
            Some(Token {
                kind: TokenKind::FLOAT,
                pos: (10..14).into(),
            })
        );
        assert_eq!(
            lexer.next(),
            Some(Token {
                kind: TokenKind::ASSIGN,
                pos: (14..15).into(),
            })
        );
    }
}
