#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::exit;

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

fn command_handler(input: &Vec<&str>) {
    if input.len() == 0 {
        return;
    }
    let command = input[0];
    let args = &input[1..];

    match command.trim() {
        "exit" => exit(0),
        "echo" => echo(args.join(" ")),
        _ => println!("{}: command not found", command),
    }
}

fn echo(input: String) {
    println!("{}", input);
}
