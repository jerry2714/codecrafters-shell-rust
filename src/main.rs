use parser::Token;
#[allow(unused_imports)]
use std::io::{self, Write};

mod commands;
mod parser;
mod lexer;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        let mut history = commands::History::new();
        history.write(input.trim());

        let tokens = lexer::split(input);
        parser::parse_and_execute(&tokens)
            .map_err(|err| {eprintln!("{}", err)})
            .ok();
    }
}
