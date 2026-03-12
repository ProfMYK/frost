mod tokenizer;
mod parser;
mod ast;
mod object;
mod evaluator;

use std::io::{self, Write};

use tokenizer::Tokenizer;
use parser::Parser;
use object::Environment;
use evaluator::eval_program;


fn main() {
    let environment = Environment::new();

    loop {
        print!(">> ");
        if let Err(e) = io::stdout().flush() {
            eprintln!("Error flushing stdout: {}", e);
            continue;
        }

        let mut input = String::new();
        if let Err(e) = io::stdin().read_line(&mut input) {
            eprintln!("Error reading line: {}", e);
            continue;
        }

        let trimmed_input = input.trim();

        match trimmed_input {
            "exit" | "quit" => {
                break;
            }
            "" => continue,
            _ => {
                let mut tokenizer = Tokenizer::new(trimmed_input.to_string());
                tokenizer.tokenize();
                let mut parser = Parser::new(tokenizer.tokens.clone());

                match parser.parse_program() {
                    Ok(program) => {
                        println!("{}", program);
                        match eval_program(program, environment.clone()) {
                            Ok(obj) => println!("{obj}"),
                            Err(err) => println!("RUNTIME ERROR: {err}")
                        }
                    }
                    Err(err) => println!("PARSER ERROR: {err}"),
                }
            }
        }
    }
}
