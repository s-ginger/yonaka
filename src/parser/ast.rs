
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Define { name: String, body: Expr },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    LiteralInt(i64),
    LiteralFloat(f64),
    Identifier(String),
    Lambda { args: String, body: Box<Expr> },
}

// c=3
