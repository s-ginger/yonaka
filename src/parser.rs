mod ast;
mod error;
use crate::lexer::tokens::TokenKind::{
    self, ARROW, ASSIGN, BACKSLASH, BANG, DASH, EOF, EQ, FLOAT, GT, GTEQ, IDENT, INT, LPAREN, LT,
    LTEQ, NEQ, PLUS, RPAREN, SLASH, STAR,
};
use crate::lexer::{Lexer, tokens::Token};
use crate::parser::ast::{Expr, Operator, Stmt, UnaryOp};
use crate::parser::error::{ParseError, ParseErrorKind, ParseResult};
use std::range::Range;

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

    fn error(&self, kind: ParseErrorKind, span: Range<usize>) -> ParseError {
        ParseError { kind, span }
    }

    fn eof_error(&self, kind: ParseErrorKind) -> ParseError {
        let pos = self.source.len();

        self.error(kind, (pos..pos).into())
    }

    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).cloned()
    }

    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos)?.clone();
        self.pos += 1;
        Some(token)
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn check(&self, kind: TokenKind) -> bool {
        self.peek().is_some_and(|token| token.kind == kind)
    }

    fn consume(&mut self, kind: TokenKind, message: &str) -> ParseResult<Token> {
        if self.check(kind) {
            return Ok(self.advance().unwrap());
        }

        let error = if let Some(token) = self.peek() {
            self.error(
                ParseErrorKind::ExpectedToken {
                    expected: message.to_string(),
                },
                token.pos,
            )
        } else {
            self.eof_error(ParseErrorKind::ExpectedToken {
                expected: message.to_string(),
            })
        };

        Err(error)
    }

    fn token_text(&self, token: &Token) -> &str {
        &self.source[token.pos.clone()]
    }

    pub fn parse(&mut self) -> ParseResult<Vec<Stmt>> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            if let Some(token) = self.peek() {
                match token.kind {
                    IDENT => statements.push(self.parse_assign()?),
                    EOF => return Ok(statements),
                    _ => {
                        return Err(self.error(
                            ParseErrorKind::UnexpectedToken {
                                found: self.token_text(&token).to_string(),
                            },
                            token.pos,
                        ));
                    }
                }
            }
        }

        Ok(statements)
    }

    fn parse_assign(&mut self) -> ParseResult<Stmt> {
        let name = self.advance().unwrap();

        self.consume(ASSIGN, "Expected '=' after identifier")?;

        let body = self.parse_expr()?;

        Ok(Stmt::Define {
            name: self.token_text(&name).to_string(),
            body,
        })
    }

    fn parse_expr(&mut self) -> ParseResult<Expr> {
        self.parse_binary_expr(0)
    }

    fn parse_lambda(&mut self) -> ParseResult<Expr> {
        self.advance();

        let mut args = Vec::new();

        while let Some(token) = self.peek() {
            if token.kind == ARROW {
                break;
            }

            if token.kind != IDENT {
                return Err(self.error(
                    ParseErrorKind::UnexpectedToken {
                        found: self.token_text(&token).to_string(),
                    },
                    token.pos,
                ));
            }

            let param = self.advance().unwrap();
            args.push(self.token_text(&param).to_string());
        }

        self.consume(ARROW, "Expected '->' after lambda parameters")?;

        let body = self.parse_expr()?;

        Ok(Expr::Lambda {
            args,
            body: Box::new(body),
        })
    }

    fn token_to_op(&self, op: Token) -> Operator {
        match op.kind {
            PLUS => Operator::Add,
            DASH => Operator::Subtract,
            STAR => Operator::Multiply,
            SLASH => Operator::Divide,
            EQ => Operator::Equal,
            NEQ => Operator::NEqual,
            GTEQ => Operator::GTEqual,
            LTEQ => Operator::LTEqual,
            GT => Operator::Greater,
            LT => Operator::LESS,
            _ => panic!("Unknown operator {}:{}", op.pos.start, op.pos.end),
        }
    }

    fn parse_binary_expr(&mut self, min_precedence: u8) -> ParseResult<Expr> {
        let mut left = self.parse_unary()?;

        while let Some(token) = self.peek() {
            let precedence = match token.kind {
                EQ | NEQ => 1,
                LT | GT | LTEQ | GTEQ => 2,
                PLUS | DASH => 3,
                STAR | SLASH => 4,
                _ => break,
            };

            if precedence < min_precedence {
                break;
            }

            let op = self.advance().unwrap();
            let right = self.parse_binary_expr(precedence + 1)?;

            left = Expr::Binary {
                left: Box::new(left),
                op: self.token_to_op(op),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> ParseResult<Expr> {
        if let Some(token) = self.peek() {
            let op = match token.kind {
                DASH => Some(UnaryOp::Negate),
                BANG => Some(UnaryOp::Not),
                _ => None,
            };

            if let Some(op) = op {
                self.advance();

                return Ok(Expr::Unary {
                    op,
                    expr: Box::new(self.parse_unary()?),
                });
            }
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> ParseResult<Expr> {
        if self.check(BACKSLASH) {
            return self.parse_lambda();
        }

        let token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.eof_error(ParseErrorKind::UnexpectedEndOfInput));
            }
        };

        let text = self.token_text(&token);

        match token.kind {
            IDENT => Ok(Expr::Identifier(text.to_string())),

            INT => {
                let value = text
                    .parse::<i64>()
                    .map_err(|_| self.error(ParseErrorKind::InvalidNumber, token.pos.clone()))?;

                Ok(Expr::LiteralInt(value))
            }

            FLOAT => {
                let value = text
                    .parse::<f64>()
                    .map_err(|_| self.error(ParseErrorKind::InvalidNumber, token.pos.clone()))?;

                Ok(Expr::LiteralFloat(value))
            }

            LPAREN => {
                let expr = self.parse_expr()?;
                self.consume(RPAREN, "Expected ')'")?;

                Ok(expr)
            }

            _ => Err(self.error(
                ParseErrorKind::UnexpectedToken {
                    found: text.to_string(),
                },
                token.pos,
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::ast::Expr::{self, Identifier};
    use crate::{
        lexer::Lexer,
        parser::ast::Operator,
        parser::{Parser, ast::Stmt},
    };

    fn parse(source: &str) -> Vec<Stmt> {
        let lexer = Lexer::new(source.to_string());
        let mut parser = Parser::new(lexer);

        parser.parse().unwrap()
    }

    #[test]
    fn parser_test() {
        let ast = parse("a = a");

        assert_eq!(
            ast[0],
            Stmt::Define {
                name: "a".to_string(),
                body: Identifier("a".to_string())
            }
        );
    }

    #[test]
    fn binary_precedence_test() {
        let ast = parse("a = 1 + 2 * 3");

        assert_eq!(ast.len(), 1);
    }

    #[test]
    fn unary_test() {
        let ast = parse("a = --5");

        assert_eq!(ast.len(), 1);
    }

    #[test]
    fn equal_test() {
        let ast = parse("a = a != z");

        assert_eq!(
            ast[0],
            Stmt::Define {
                name: "a".to_string(),
                body: Expr::Binary {
                    left: Box::new(Identifier("a".to_string())),
                    right: Box::new(Identifier("z".to_string())),
                    op: Operator::NEqual
                }
            }
        );
    }

    #[test]
    fn lambda_test() {
        let ast = parse(r"a = \ x -> x");

        assert_eq!(
            ast[0],
            Stmt::Define {
                name: "a".to_string(),
                body: Expr::Lambda {
                    args: vec!["x".to_string()],
                    body: Box::new(Expr::Identifier("x".to_string())),
                },
            }
        );
    }
}
