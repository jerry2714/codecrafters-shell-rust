use std::collections::HashMap;
#[allow(unused_imports)]
use std::io::{self, Write};
use crate::commands::{BuiltinCommand, CommandFn, CommandHandler};
use crate::commands::BuiltinCommand::History;

mod commands;
mod parser;
mod lexer;



fn main() {
    let mut command_handler = CommandHandler::new();
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        command_handler.history.add(input.trim());

        let tokens = lexer::split(input);
        parser::parse_and_execute(&tokens, &mut command_handler)
            .map_err(|err| {eprintln!("{}", err)})
            .ok();
    }
}
