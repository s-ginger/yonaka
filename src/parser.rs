mod ast;
use crate::lexer::tokens::TokenKind::{
    ASSIGN, DASH, FLOAT, IDENT, INT, LPAREN, PLUS, RPAREN, SLASH, STAR,
};
use crate::lexer::{Lexer, tokens::Token};
use crate::parser::ast::{Expr, Operator, Stmt, UnaryOp};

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

        if self.peek().is_none_or(|token| token.kind != ASSIGN) {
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
        self.parse_binary_expr(0)
    }

    fn token_to_op(&self, op: Token) -> Operator {
        match op.kind {
            PLUS => Operator::Add,
            DASH => Operator::Subtract,
            STAR => Operator::Multiply,
            SLASH => Operator::Divide,
            _ => panic!("Unknown operator {}:{}", op.pos.start, op.pos.end),
        }
    }

    fn parse_binary_expr(&mut self, min_precedence: u8) -> Expr {
        let mut left = self.parse_unary();

        while let Some(token) = self.peek() {
            let precedence = match token.kind {
                PLUS | DASH => 1,
                STAR | SLASH => 2,
                _ => break,
            };

            if precedence < min_precedence {
                break;
            }

            let op = self.advance().unwrap();

            let right = self.parse_binary_expr(precedence + 1);

            left = Expr::Binary {
                left: Box::new(left),
                op: self.token_to_op(op),
                right: Box::new(right),
            };
        }

        left
    }

    fn parse_unary(&mut self) -> Expr {
        if let Some(token) = self.peek() {
            let op = match token.kind {
                DASH => Some(UnaryOp::Negate),
                PLUS => Some(UnaryOp::Positive),
                // BANG => Some(UnaryOp::Not),
                _ => None,
            };

            if let Some(op) = op {
                self.advance();

                return Expr::Unary {
                    op,
                    expr: Box::new(self.parse_unary()),
                };
            }
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Expr {
        let token = self.advance().expect("Expected expression");

        match token.kind {
            IDENT => Expr::Identifier(self.token_text(&token).to_string()),

            INT => Expr::LiteralInt(self.token_text(&token).parse::<i64>().unwrap()),

            FLOAT => Expr::LiteralFloat(self.token_text(&token).parse::<f64>().unwrap()),

            LPAREN => {
                let expr = self.parse_expr();

                if self.advance().is_none_or(|t| t.kind != RPAREN) {
                    panic!("Expected ')'");
                }

                expr
            }

            _ => panic!("Unexpected token"),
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

    #[test]
    fn binary_precedence_test() {
        let lexer = Lexer::new("a = 1 + 2 * 3".to_string());
        let mut parser = Parser::new(lexer);

        let ast = parser.parse();

        assert_eq!(ast.len(), 1);
    }

    #[test]
    fn unary_test() {
        let lexer = Lexer::new("a = --5".to_string());
        let mut parser = Parser::new(lexer);

        let ast = parser.parse();

        assert_eq!(ast.len(), 1);
    }
}
