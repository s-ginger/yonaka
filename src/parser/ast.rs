#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Define { name: String, body: Expr },
}

#[allow(dead_code, unused)]
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    LiteralInt(i64),
    LiteralFloat(f64),
    Identifier(String),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        op: Operator,
        right: Box<Expr>,
    },
    Lambda {
        args: Vec<String>,
        body: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
    Add,
    Subtract,

    Multiply,
    Divide,

    Equal,  // ==
    NEqual, // !=

    Greater, // >
    LESS,    // <

    GTEqual, // >=
    LTEqual, // <=
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Negate,
    Not,
}
