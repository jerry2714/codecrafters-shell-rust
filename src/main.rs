use crate::commands::CommandEnum;
#[allow(unused_imports)]
use std::io::{self, Write};

mod commands;
mod execution_tree;
mod parser;
mod p2;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        command_handler(&split(input))
    }
}

fn split(input: &str) -> Vec<String> {
    let input = input.trim();
    let mut result: Vec<String> = Vec::new();
    let mut start: usize = 0;
    let mut end: usize = 0;
    let chars = input.chars();

    enum State {
        SingleQuoted,
        DoubleQuoted,
        UnQuoted,
        BackSlashOutsideQuote,
        BackSlashInsideDoubleQuote,
        RedirectNotation,
    }

    fn push_token(token: &mut String, input: &str, start: &mut usize, end: usize) {
        if *start < end {
            token.push_str(&input[*start..end]);
        }
        // skip the character which index at `end`. because only when the character is something
        // should be skipped (like ' ' and '\'') will trigger this function.
        *start = end + 1
    }

    let mut current_state = State::UnQuoted;
    let mut current_token = String::new();
    for c in chars {
        let mut push_until_current_char = false;
        let mut complete_token = false;
        match current_state {
            State::SingleQuoted => match c {
                '\'' => {
                    current_state = State::UnQuoted;
                    push_until_current_char = true;
                }
                _ => {}
            },
            State::DoubleQuoted => match c {
                '"' => {
                    current_state = State::UnQuoted;
                    push_until_current_char = true;
                },
                '\\' => {
                    current_state = State::BackSlashInsideDoubleQuote;
                    push_until_current_char = true;
                },
                _ => {}
            },
            State::BackSlashOutsideQuote => match c {
                _ => {
                    current_state = State::UnQuoted
                }
            },
            State::BackSlashInsideDoubleQuote => {
                match c {
                    '\"' | '\\' | '$' | '`' | '\n' => {
                        current_token.push(c);
                    },
                    _ => {
                        current_token.push('\\');
                        current_token.push(c);
                    }
                }
                start = end + 1;
                current_state = State::DoubleQuoted;
            }
            State::UnQuoted => match c {
                '\'' => {
                    current_state = State::SingleQuoted;
                    push_until_current_char = true;
                }
                '"' => {
                    current_state = State::DoubleQuoted;
                    push_until_current_char = true;
                },
                '\\' => {
                    current_state = State::BackSlashOutsideQuote;
                    push_until_current_char = true;
                }
                ' ' => {
                    push_until_current_char = true;
                    complete_token = true;
                }
                _ => {}
            },
        }
        if push_until_current_char {
            push_token(&mut current_token, input, &mut start, end);
        }
        if complete_token && current_token.len() > 0 {
            result.push(current_token);
            current_token = String::new(); // prepare new token
        }
        end = end + 1;
    }
    push_token(&mut current_token, input, &mut start, end);
    result.push(current_token);
    return result;
}

fn command_handler(input: &Vec<String>) {
    if input.len() == 0 {
        return;
    }
    let command_str = &input[0];
    let command: CommandEnum = command_str.parse().unwrap();
    let args = &input[1..].iter().map(String::as_str).collect::<Vec<&str>>();
    command.exec(command_str.as_str(), args);
}
