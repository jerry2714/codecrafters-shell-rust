use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::{env, fs};
use std::env::{current_dir, set_current_dir};
use std::process::Stdio;
use std::str::FromStr;

pub(crate) type Command = fn(&str, &[&str]) -> i32;
pub(crate) enum CommandEnum {
    Exit,
    Echo,
    Type,
    PWD,
    CD,
    Unknown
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
            CommandEnum::PWD => pwd,
            CommandEnum::CD => cd,
            CommandEnum::Unknown => try_external
        }
    }
}
impl FromStr for CommandEnum {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "exit" => Ok(CommandEnum::Exit),
            "echo" => Ok(CommandEnum::Echo),
            "type" => Ok(CommandEnum::Type),
            "pwd" => Ok(CommandEnum::PWD),
            "cd" => Ok(CommandEnum::CD),
            _ => Ok(CommandEnum::Unknown)
        }
    }
}

fn exit(_cmd: &str, _args: &[&str]) -> i32 {
    std::process::exit(0)
}
fn echo(_cmd: &str, args: &[&str]) -> i32 {
    println!("{}", args.join(" "));
    return 0;
}

fn _type(_cmd: &str, args: &[&str]) -> i32 {
    let search_cmd = args.join(" ");
    
    match search_cmd.as_str().parse().unwrap() {
        CommandEnum::Unknown => {
            let cmd_absolute_path = find_external(&search_cmd);
            if cmd_absolute_path.len() > 0 {
                println!("{} is {}", search_cmd, cmd_absolute_path);
            } else {
                println!("{}: not found", search_cmd);
            }
        },
        _ => println!("{} is a shell builtin", search_cmd)
    }
    return 0;
}

fn pwd (_cmd: &str, _args: &[&str]) -> i32 {
    match current_dir() {
        Ok(dir) => println!("{}", dir.display()),
        Err(e) => panic!("{}", e)
    }
    return 0;
}

fn cd (_cmd: &str, args: &[&str]) -> i32 {
    let target_dir: PathBuf = if args.len() > 0 {
       match args[0] {
           "~" => env::home_dir().expect("Could not get home dir"),
           _ => PathBuf::from(args[0])
       }
    } else {
         env::home_dir().expect("Could not get home dir")
    };
    if !target_dir.is_dir() {
        println!("cd: {}: No such file or directory", target_dir.display());
    } else {
        set_current_dir(target_dir).expect("unknown error");
    }
    return 0;
}

fn find_external(search_cmd: &str) -> String {
    let path_env = env::var("PATH").unwrap_or_else(|_| "/usr/local/bin".to_string());
    let path_dirs: Vec<&str> = path_env.split(":").collect();

    for path_dir in path_dirs.iter() {
        let path = Path::new(path_dir);
        let cmd_absolute_path = path.join(&search_cmd);
        if cmd_absolute_path.exists() {
            let exists = fs::metadata(&cmd_absolute_path)
                .map(|meta| meta.permissions().mode() & 0o111 != 0)
                .unwrap_or(false);
            if exists {
                return String::from(cmd_absolute_path.to_str().unwrap());
            }
        }
    }
    return String::from("");
}

fn try_external(cmd: &str, args: &[&str]) -> i32 {
    let cmd_absolute_path = find_external(cmd);
    if cmd_absolute_path.len() > 0 {
        std::process::Command::new(cmd)
            .args(args)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .output().expect("unknown error");
    } else {
        println!("{}: command not found", cmd);
    }
    return 0;
}

