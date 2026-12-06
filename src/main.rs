use std::fs;

use crate::{lexer::Lexer, parser::Parser};

mod lexer;
mod parser;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    println!("Program: {}", args[0]);
    println!("First argument: {}", args[1]);

    let content = fs::read_to_string(args[1].clone()).expect("Не удалось прочитать файл");

    let lexer = Lexer::new(content);

    let mut parser = Parser::new(lexer);

    match parser.parse() {
        Ok(ast) => println!("{:?}", ast),
        Err(error) => println!("{:?}", error),
    }
}
