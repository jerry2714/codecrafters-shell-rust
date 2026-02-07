use crate::commands::{BuiltinCommand, CommandHandler};
use rustyline::completion::Completer;
use rustyline::config::Configurer;
use rustyline::history::DefaultHistory;
use rustyline::{Context, Editor, Helper, Highlighter, Hinter, Validator};
use strum::IntoEnumIterator;

mod commands;
mod parser;
mod lexer;

#[derive(Helper, Validator, Highlighter, Hinter)]
struct CommandCompleter {
    completable_phrases: Vec<String>,
}
impl CommandCompleter {
    fn new() -> CommandCompleter {
        let completable_phrases = BuiltinCommand::iter()
            .map(|cmd| cmd.to_string())
            .collect();
        CommandCompleter { completable_phrases }
    }
}
impl Completer for CommandCompleter {
    type Candidate = String;

    fn complete(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        for phrase in &self.completable_phrases {
            if phrase.starts_with(line) && pos < phrase.len() {
                return Ok((0, vec![phrase.to_string() + " "]));
            }
        }
        return Ok((0, vec![]));
    }
}

fn main() -> rustyline::Result<()> {
    let mut rl: Editor<CommandCompleter, DefaultHistory> = Editor::new()?;
    rl.set_auto_add_history(true);
    rl.set_helper(Some(CommandCompleter::new()));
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
