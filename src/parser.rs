mod ast;

use crate::lexer::tokens::TokenKind::{ASSIGN, IDENT};
use crate::lexer::{Lexer, tokens::Token};
use crate::parser::ast::Stmt;

#[allow(dead_code, unused)]
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

#[allow(dead_code, unused)]
impl Parser {
    pub fn new(lexer: Lexer) -> Self {
        Self {
            tokens: lexer.collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).cloned()
    }

    fn peek_next(&self) -> Option<Token> {
        self.tokens.get(self.pos + 1).cloned()
    }

    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos)?.clone();
        self.pos += 1;
        Some(token)
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    pub fn parse(&mut self) -> Vec<Stmt> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            if let Some(token) = self.peek() {
                match token.kind {
                    IDENT => self.parse_ident(),
                    _ => {}
                }
            }
        }

        statements
    }

    fn parse_ident(&mut self) {
        if let Some(token) = self.peek_next() {
            if token.kind == ASSIGN {
                self.parse_assign()
            }
        }
        return;
    }

    fn parse_assign(&mut self) {
        todo!()
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn parser_test() {
        todo!()
    }
}
