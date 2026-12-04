use crate::lexer::Lexer;

#[allow(dead_code, unused)]
pub struct Parser {
    lexer: Lexer,
    pos: usize,
}

#[allow(dead_code, unused)]
impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        Self { lexer, pos: 0 }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn parser_test() {
        todo!()
    }
}
