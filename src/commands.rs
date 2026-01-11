use std::{env, fs};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

static BUILTIN_COMMANDS: &[&str] = &["exit", "echo", "type"];
type Command = fn(&str, &[&str]) -> i32;
pub(crate) enum CommandEnum {
    Exit,
    Echo,
    Type,
    None
}

impl CommandEnum {
    pub(crate) fn exec(&self, cmd: &str, args: &[&str]) -> i32 {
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

fn exit(_cmd: &str, _input: &[&str]) -> i32 {
    std::process::exit(0)
}
fn echo(_cmd: &str, input: &[&str]) -> i32 {
    println!("{}", input.join(" "));
    return 0;
}

fn _type(_cmd: &str, input: &[&str]) -> i32 {
    let search_cmd = input.join(" ");
    let path_env = env::var("PATH").unwrap_or_else(|_| "/usr/local/bin".to_string());
    let path_dirs: Vec<&str> = path_env.split(":").collect();

    if BUILTIN_COMMANDS.contains(&search_cmd.as_str()) {
        println!("{} is a shell builtin", search_cmd);
    } else {
        let mut exists = false;
        for path_dir in path_dirs.iter() {
            let path = Path::new(path_dir);
            let cmd_absolute_path = path.join(&search_cmd);
            if cmd_absolute_path.exists() {
                let executable = fs::metadata(&cmd_absolute_path)
                    .map(|meta| meta.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false);
                if executable {
                    println!("{} is {}", search_cmd, cmd_absolute_path.display());
                    exists = true;
                    break
                }
            }
        }
        if !exists {
            println!("{}: not found", search_cmd);
        }
    }
    return 0;
}

fn not_found(cmd: &str, _input: &[&str]) -> i32 {
    println!("{}: command not found", cmd);
    return 0;
}

pub fn get_command(command_str: &str) -> CommandEnum {
    return match command_str.trim() {
        "exit" => CommandEnum::Exit,
        "echo" => CommandEnum::Echo,
        "type" => CommandEnum::Type,
        _ => CommandEnum::None
    }
}