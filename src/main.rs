use std::collections::HashSet;
use std::env;
use std::path::Path;
use crate::commands::{BuiltinCommand, CommandHandler};
use rustyline::completion::Completer;
use rustyline::config::Configurer;
use rustyline::history::DefaultHistory;
use rustyline::{CompletionType, Config, Context, Editor, Helper, Highlighter, Hinter, Validator};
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
        let mut completable_phrases: Vec<String> = BuiltinCommand::iter()
            .map(|cmd| cmd.to_string())
            .collect();

        completable_phrases.append(&mut CommandCompleter::collect_all_external_commands());
        CommandCompleter { completable_phrases }
    }
    fn collect_all_external_commands() -> Vec<String> {
        let path_env = env::var("PATH").unwrap_or_else(|_| "/usr/local/bin".to_string());
        let path_dirs: Vec<&str> = path_env.split(":").collect();

        let mut result: Vec<String> = Vec::new();

        for path_dir in path_dirs.iter() {
            let path = Path::new(path_dir);
            if path.is_dir() {
                for file in path.read_dir().unwrap() {
                    if let Ok(file) = file && !file.path().is_dir() {
                        result.push(file.file_name().display().to_string());
                    }
                }
            }
        }
        return result;
    }
}
impl Completer for CommandCompleter {
    type Candidate = String;

    fn complete(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        let mut candidates: HashSet<String> = HashSet::new();
        for phrase in &self.completable_phrases {
            if phrase.starts_with(line) && pos < phrase.len() {
                candidates.insert(phrase.to_string());
            }
        }
        let mut candidates:Vec<String> = candidates.into_iter().collect();
        candidates.sort();
        if candidates.len() == 1 {
            return Ok((0, vec![candidates[0].clone() + " "]))
        }
        Ok((0, candidates))
    }
}

fn main() -> rustyline::Result<()> {
    let config = Config::builder()
        .completion_type(CompletionType::List)
        .build();
    let mut rl: Editor<CommandCompleter, DefaultHistory> = Editor::with_config(config)?;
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
