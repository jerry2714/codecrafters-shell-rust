use std::collections::HashMap;
#[allow(unused_imports)]
use std::io::{self, Write};
use rustyline::config::Configurer;
use rustyline::DefaultEditor;
use crate::commands::{BuiltinCommand, CommandFn, CommandHandler};
use crate::commands::BuiltinCommand::History;

mod commands;
mod parser;
mod lexer;



fn main() -> rustyline::Result<()> {
    let mut rl = DefaultEditor::new()?;
    rl.set_auto_add_history(true);
    let mut command_handler = CommandHandler::new();
    loop {
        let input = rl.readline("$ ")?;
        let input = input.trim();
        command_handler.history.add(input.trim());

        let tokens = lexer::split(input);
        parser::parse_and_execute(&tokens, &mut command_handler)
            .map_err(|err| {eprintln!("{}", err)})
            .ok();
    }
}
