pub enum Stmt {
    Define { name: String, body: Expr },
}

pub enum Expr {
    LiteralInt(i64),
    LiteralFloat(f64),
    Identifier(String),
    Lambda { args: Vec<String>, body: Box<Expr> },
}

// c=3
