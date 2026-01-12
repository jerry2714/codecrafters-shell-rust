#[allow(unused_imports)]
use std::io::{self, Write};
use std::str::FromStr;
use crate::commands::CommandEnum;

mod commands;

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

fn split(input: &str) -> Vec<&str> {
    input.trim().split_whitespace().collect()
}

fn command_handler(input: &[&str]) {
    if input.len() == 0 {
        return;
    }
    let command_str = input[0];
    let command: CommandEnum = command_str.parse().unwrap();
    let args = &input[1..];
    command.exec(command_str, args);
}

