#[allow(unused_imports)]
use std::io::{self, Write};
use crate::CommandEnum::{Echo, Exit, Type};

type Command = fn(&str, &[&str]) -> i32;

static BUILTIN_COMMANDS: &[&str] = &["exit", "echo", "type"];

enum CommandEnum {
    Exit,
    Echo,
    Type,
    None
}
impl CommandEnum {
    fn exec(&self, cmd: &str, args: &[&str]) -> i32 {
        self.command()(cmd, args)
    }
    fn command(&self) -> Command {
        match self {
            CommandEnum::Exit  => exit,
            CommandEnum::Echo => echo,
            CommandEnum::Type  => _type,
            CommandEnum::None => not_found
        }
    }
}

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
    let command = get_command(command_str);
    let args = &input[1..];
    command.exec(command_str, args);
}

fn get_command(command_str: &str) -> CommandEnum {
    return match command_str.trim() {
        "exit" => CommandEnum::Exit,
        "echo" => CommandEnum::Echo,
        "type" => CommandEnum::Type,
        _ => CommandEnum::None
    }
}

fn exit(cmd: &str, input: &[&str]) -> i32 {
    std::process::exit(0)
}
fn echo(cmd: &str, input: &[&str]) -> i32 {
    println!("{}", input.join(" "));
    return 0;
}

fn _type(cmd: &str, input: &[&str]) -> i32 {
    let search_cmd = input.join(" ");
    if BUILTIN_COMMANDS.contains(&search_cmd.as_str()) {
        println!("{} is a shell builtin", search_cmd);
    } else {
        println!("{}: not found", search_cmd);
    }
    return 0;
}

fn not_found(cmd: &str, input: &[&str]) -> i32 {
    println!("{}: command not found", cmd);
    return 0;
}
