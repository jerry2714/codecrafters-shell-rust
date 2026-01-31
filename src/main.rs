use parser::Token;
#[allow(unused_imports)]
use std::io::{self, Write};

mod commands;
mod parser;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        let tokens = split(input);
        parser::parse_and_execute(&tokens)
            .map_err(|err| {eprintln!("{}", err)})
            .ok();
    }
}

fn split(input: &str) -> Vec<Token> {
    let input = input.trim();
    let mut result: Vec<Token> = Vec::new();
    let mut start: usize = 0;
    let mut end: usize = 0;
    enum State {
        SingleQuoted,
        DoubleQuoted,
        UnQuoted,
        BackSlashOutsideQuote,
        BackSlashInsideDoubleQuote,
        RedirectNotation,
    }

    fn update_current_token(token: &mut String, input: &str, start: &mut usize, end: usize, skip: bool) {
        if *start < end {
            token.push_str(&input[*start..end]);
        }
        // skip the character which index at `end`. because only when the character is something
        // should be skipped (like ' ' and '\'') will trigger this function.
        if skip {
            *start = end + 1
        } else {
            *start = end;
        }
    }
    fn complete_token(current_token: &mut String, ctor: fn(String) -> Token) -> Result<Token, String> {
        if current_token.len() > 0 {
            let result = Result::Ok(ctor(current_token.clone()));
            *current_token = String::new(); // prepare new token
            return result;
        }
        return Result::Err(String::from(""));
    }

    let mut current_state = State::UnQuoted;
    let mut current_token = String::new();
    macro_rules! update_current_token {
        () => {
            update_current_token(&mut current_token, input, &mut start, end, true);
        };
        ($skip: tt) => {
            update_current_token(&mut current_token, input, &mut start, end, $skip);
        }
    }
    macro_rules! complete_token {
        ($type:expr) => {
            if current_token.len() > 0 {
                result.push(complete_token(&mut current_token, $type).expect("error at creating token"));
            }
        };
    }

    for c in input.chars() {
        match current_state {
            State::SingleQuoted => match c {
                '\'' => {
                    current_state = State::UnQuoted;
                    update_current_token!();
                }
                _ => {}
            },
            State::DoubleQuoted => match c {
                '"' => {
                    current_state = State::UnQuoted;
                    update_current_token!();
                },
                '\\' => {
                    current_state = State::BackSlashInsideDoubleQuote;
                    update_current_token!();
                },
                _ => {}
            },
            State::BackSlashOutsideQuote => {
                current_state = State::UnQuoted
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
            State::RedirectNotation => {
                current_state = match c {
                    ' ' => State::UnQuoted,
                    '\'' => State::SingleQuoted,
                    '\"' => State::DoubleQuoted,
                    '\\' => State::BackSlashOutsideQuote,
                    '>' => State::RedirectNotation,
                    _ => State::UnQuoted
                };
                let skip = match c {
                    ' ' | '\'' | '\"' | '\\' | '>' => true,
                    _ => false
                };
                match current_state {
                    State::RedirectNotation => {}
                    _ => {
                        update_current_token!(skip);
                        complete_token!(Token::REDIRECT);
                    }
                }
            }
            State::UnQuoted => {
                match c {
                    '\'' | '"' | '\\' | ' ' => { update_current_token!(); }
                    _ => {}
                }
                current_state = match c {
                    '\'' => State::SingleQuoted,
                    '"' => State::DoubleQuoted,
                    '\\' => State::BackSlashOutsideQuote,
                    '>' => State::RedirectNotation,
                    _ => current_state
                };
                if c == ' ' {
                    complete_token!(Token::WORD);
                } else if c == '|' {
                    update_current_token!();
                    complete_token!(Token::WORD);
                    result.push(Token::PIPE);
                }
            }
        }
        end = end + 1;
    }
    update_current_token!();
    complete_token!(Token::WORD);
    return result;
}
