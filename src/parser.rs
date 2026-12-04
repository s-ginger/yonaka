mod ast;
use crate::lexer::tokens::TokenKind::{ASSIGN, FLOAT, IDENT, INT};
use crate::lexer::{Lexer, tokens::Token};
use crate::parser::ast::{Expr, Stmt};

#[allow(dead_code, unused)]
pub struct Parser {
    source: String,
    tokens: Vec<Token>,
    pos: usize,
}

#[allow(dead_code, unused)]
impl Parser {
    pub fn new(lexer: Lexer) -> Self {
        Self {
            source: String::from(lexer.get_source()),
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

    fn token_text(&self, token: &Token) -> &str {
        &self.source[token.pos.clone()]
    }

    pub fn parse(&mut self) -> Vec<Stmt> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            if let Some(token) = self.peek() {
                match token.kind {
                    IDENT => statements.push(self.parse_assign()),
                    _ => {
                        self.advance();
                    }
                }
            }
        }

        statements
    }

    fn parse_assign(&mut self) -> Stmt {
        let name = self.advance().unwrap();

        if self.peek().unwrap().kind != ASSIGN {
            panic!("Expected '=' after identifier");
        }

        self.advance();

        let body = self.parse_expr();

        Stmt::Define {
            name: self.token_text(&name).to_string(),
            body,
        }
    }

    fn parse_expr(&mut self) -> Expr {
        let token = self.advance().unwrap();

        match token.kind {
            IDENT => Expr::Identifier(self.token_text(&token).to_string()),
            INT => Expr::LiteralInt(self.token_text(&token).parse::<i64>().unwrap()),
            FLOAT => Expr::LiteralFloat(self.token_text(&token).parse::<f64>().unwrap()),
            _ => todo!("Unsupported expression"),
        }
    }
    
}

#[cfg(test)]
mod tests {
    use crate::parser::ast::Expr::Identifier;
    use crate::{
        lexer::Lexer,
        parser::{Parser, ast::Stmt},
    };
    #[test]
    fn parser_test() {
        let source = String::from("a = a");
        let lexer = Lexer::new(source);
        let mut parser = Parser::new(lexer);
        let ast = parser.parse();

        assert_eq!(
            ast[0],
            Stmt::Define {
                name: String::from("a"),
                body: Identifier(String::from("a"))
            }
        )
    }
}
