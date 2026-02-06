use crate::commands::{CommandHandler};
use rustyline::config::Configurer;
use rustyline::DefaultEditor;
#[allow(unused_imports)]
use std::io::{self, Write};

mod commands;
mod parser;
mod lexer;



fn main() -> rustyline::Result<()> {
    let mut rl = DefaultEditor::new()?;
    rl.set_auto_add_history(true);
    let mut command_handler = CommandHandler::new();
    command_handler.history.load_from_env();
    loop {
        let input = rl.readline("$ ")?;
        let input = input.trim();
        command_handler.history.add(input.trim());

        let tokens = lexer::split(input);
        let result = parser::parse_and_execute(&tokens, &mut command_handler)
            .map_err(|err| {eprintln!("{}", err)});
        if result.is_err() {
            return Ok(());
        }
    }
}
