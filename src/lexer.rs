pub mod tokens;
use crate::lexer::tokens::{
    Token,
    TokenKind::{DASH, LPAREN, PLUS, RPAREN, SLASH, STAR},
};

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

    fn advance(&mut self) {
        if let Some(ch) = self.peek() {
            self.pos += ch.len_utf8();
        }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    pub fn token_text(&self, token: &Token) -> &str {
        &self.src[token.pos.clone()]
    }

    pub fn get_source(&self) -> &str {
        self.src.as_str()
    }

    fn next_token(&mut self) -> Token {
        while self.peek().is_some_and(char::is_whitespace) {
            self.advance();
        }

        let start = self.pos;

        if matches!(self.peek(), Some('\\')) {
            self.advance();

            return Token {
                kind: tokens::TokenKind::BACKSLASH,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('>')) {
            self.advance();

            if matches!(self.peek(), Some('=')) {
                self.advance();
                return Token {
                    kind: tokens::TokenKind::GTEQ,
                    pos: (start..self.pos).into(),
                };
            }

            return Token {
                kind: tokens::TokenKind::GT,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('<')) {
            self.advance();

            if matches!(self.peek(), Some('=')) {
                self.advance();
                return Token {
                    kind: tokens::TokenKind::LTEQ,
                    pos: (start..self.pos).into(),
                };
            }

            return Token {
                kind: tokens::TokenKind::LT,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('=')) {
            self.advance();

            if matches!(self.peek(), Some('=')) {
                self.advance();
                return Token {
                    kind: tokens::TokenKind::EQ,
                    pos: (start..self.pos).into(),
                };
            }

            return Token {
                kind: tokens::TokenKind::ASSIGN,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('!')) {
            self.advance();

            if matches!(self.peek(), Some('=')) {
                self.advance();
                return Token {
                    kind: tokens::TokenKind::NEQ,
                    pos: (start..self.pos).into(),
                };
            }

            return Token {
                kind: tokens::TokenKind::BANG,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('+')) {
            self.advance();
            return Token {
                kind: PLUS,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('*')) {
            self.advance();
            return Token {
                kind: STAR,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('/')) {
            self.advance();

            if matches!(self.peek(), Some('/')) {
                self.advance();

                // Single-line comment
                while !matches!(self.peek(), None | Some('\n')) {
                    self.advance();
                }

                return self.next_token();
            }

            return Token {
                kind: SLASH,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('(')) {
            self.advance();
            return Token {
                kind: LPAREN,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some(')')) {
            self.advance();
            return Token {
                kind: RPAREN,
                pos: (start..self.pos).into(),
            };
        }

        if matches!(self.peek(), Some('-')) {
            self.advance();

            if matches!(self.peek(), Some('>')) {
                self.advance();
                return Token {
                    kind: tokens::TokenKind::ARROW,
                    pos: (start..self.pos).into(),
                };
            }

            return Token {
                kind: DASH,
                pos: (start..self.pos).into(),
            };
        }

        if self.peek().is_some_and(char::is_alphabetic) {
            while self.peek().is_some_and(char::is_alphabetic) {
                self.advance();
            }

            return Token {
                kind: tokens::TokenKind::IDENT,
                pos: (start..self.pos).into(),
            };
        }

        if self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.advance();
            }

            let mut kind = tokens::TokenKind::INT;

            if self.peek() == Some('.') {
                self.advance();

                while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                    self.advance();
                }

                kind = tokens::TokenKind::FLOAT;
            }

            return Token {
                kind,
                pos: (start..self.pos).into(),
            };
        }

        return Token {
            kind: tokens::TokenKind::EOF,
            pos: (start..self.pos).into(),
        };
    }
}

impl Iterator for Lexer {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(_) = self.peek() {
            Some(self.next_token())
        } else {
            None
        }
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
