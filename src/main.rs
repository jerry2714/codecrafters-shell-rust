#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::exit;

fn main() {
    while true {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "exit" =>  exit(0),
            _ => {}
        }

        println!("{}: command not found", input.trim());
    }
}
