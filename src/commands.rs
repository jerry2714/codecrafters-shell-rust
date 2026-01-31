use std::env::{current_dir, set_current_dir};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::str::FromStr;
use std::{env, fs, io};

pub(crate) type CommandFn = fn(&str, &Vec<String>, &mut dyn InputTarget, &mut dyn OutputTarget, &mut dyn OutputTarget) -> i32;

pub(crate) enum CommandEnum {
    Exit,
    Echo,
    Type,
    PWD,
    CD,
    Unknown
}


pub(crate) trait ToStdio {
    fn to_stdio(&self) -> Stdio;
}

pub trait OutputTarget: ToStdio + Write {
}

pub trait InputTarget: ToStdio {}


pub struct Command {
    cmd: String,
    args: Vec<String>,
    stdin: Box<dyn InputTarget>,
    stdout: Box<dyn OutputTarget>,
    stderr:  Box<dyn OutputTarget>,
    redirect_flag: bool,
}

impl Command {
    pub fn update_stdout<T: OutputTarget + 'static>(&mut self, stdout: T) {
        self.stdout = Box::new(stdout);
    }
    pub fn set_redirect_flag(&mut self) {
        self.redirect_flag = true;
    }
    pub fn update_stderr<T: OutputTarget + 'static>(&mut self, stderr: T) {
        self.stderr = Box::new(stderr);
    }
    pub fn update_stdin<T: InputTarget + 'static>(&mut self, stdin: T) {
        self.stdin = Box::new(stdin);
    }
}

struct SimpleOutputTarget;

impl ToStdio for SimpleOutputTarget {
    fn to_stdio(&self) -> Stdio {
        Stdio::inherit()
    }
}

impl Write for SimpleOutputTarget {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        io::stdout().write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        io::stdout().flush()
    }
}

impl OutputTarget for SimpleOutputTarget {

}

struct SimpleInputTarget;

impl ToStdio for SimpleInputTarget {
    fn to_stdio(&self) -> Stdio {
        Stdio::inherit()
    }
}

impl InputTarget for SimpleInputTarget {}

impl Command {
    pub fn new (cmd: &str, args: Vec<String>) -> Command {
        Command {
            cmd: cmd.to_string(),
            args,
            stdin: Box::new(SimpleInputTarget),
            stdout: Box::new(SimpleOutputTarget),
            stderr: Box::new(SimpleOutputTarget),
            redirect_flag: false,
        }
    }
    pub fn exec(&mut self) -> i32 {
        let command: CommandEnum = self.cmd.parse().unwrap();
        command.command()(&*self.cmd, &self.args,
                          &mut *self.stdin, &mut *self.stdout, &mut *self.stderr)
    }
}

impl CommandEnum {
    fn command(&self) -> CommandFn {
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

macro_rules! output {
    ($write:expr, $fmt_str:expr, $($args:tt)*) => {{
        writeln!($write, $fmt_str, $($args)*).expect("failed on write");
    }};
}

fn exit(_cmd: &str, _args: &Vec<String>, _stdin: &mut dyn InputTarget, _stdout: &mut dyn OutputTarget, _stderr: &mut dyn OutputTarget)  -> i32 {
    std::process::exit(0)
}
fn echo(_cmd: &str, args: &Vec<String>, _stdin: &mut dyn InputTarget, stdout: &mut dyn OutputTarget, _stderr: &mut dyn OutputTarget)  -> i32 {
    output!(stdout, "{}", args.join(" "));
    return 0;
}

fn _type(_cmd: &str, args: &Vec<String>, _stdin: &mut dyn InputTarget, stdout: &mut dyn OutputTarget, _stderr: &mut dyn OutputTarget)  -> i32 {
    let search_cmd = args.join(" ");
    
    match search_cmd.as_str().parse().unwrap() {
        CommandEnum::Unknown => {
            let cmd_absolute_path = find_external(&search_cmd);
            if cmd_absolute_path.len() > 0 {
                output!(stdout, "{} is {}", search_cmd, cmd_absolute_path);
            } else {
                output!(stdout, "{}: not found", search_cmd);
            }
        },
        _ => {
            output!(stdout, "{} is a shell builtin", search_cmd);
        }
    }
    return 0;
}

fn pwd (_cmd: &str, _args: &Vec<String>, _stdin: &mut dyn InputTarget, stdout: &mut dyn OutputTarget, _stderr: &mut dyn OutputTarget)  -> i32 {
    match current_dir() {
        Ok(dir) => output!(stdout, "{}", dir.display()),
        Err(e) => panic!("{}", e)
    }
    return 0;
}

fn cd (_cmd: &str, args: &Vec<String>, _stdin: &mut dyn InputTarget, stdout: &mut dyn OutputTarget, _stderr: &mut dyn OutputTarget)  -> i32 {
    let target_dir: PathBuf = if args.len() > 0 {
       match args[0].as_str() {
           "~" => env::home_dir().expect("Could not get home dir"),
           _ => PathBuf::from(args[0].as_str())
       }
    } else {
         env::home_dir().expect("Could not get home dir")
    };
    if !target_dir.is_dir() {
        output!(stdout, "cd: {}: No such file or directory", target_dir.display());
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

fn try_external(cmd: &str, args: &Vec<String>, stdin: &mut dyn InputTarget, stdout: &mut dyn OutputTarget, stderr: &mut dyn OutputTarget) -> i32 {
    let cmd_absolute_path = find_external(cmd);
    if cmd_absolute_path.len() > 0 {
        std::process::Command::new(cmd)
            .args(args)
            .stdin(stdin.to_stdio())
            .stdout(stdout.to_stdio())
            .stderr(stderr.to_stdio())
            .output().expect("unknown error");
    } else {
        println!("{}: command not found", cmd);
    }
    return 0;
}

