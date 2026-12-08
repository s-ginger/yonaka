use std::range::Range;

enum Type {
    I32,
    I64,
    ADRESS,
    NamedType { name: String, pos: Range<usize> },
}

enum Node {
    Values {
        name: String,
        ty: Type,
        pos: Range<usize>,
    },
    Operations {
        name: String,
        args: Vec<Node>,
        pos: Range<usize>,
    },
    Symbol {
        name: String,
        ty: Type,
        body: Box<Node>,
        pos: Range<usize>,
    },
}

trait Check {
    fn check(&self) -> bool;
}
