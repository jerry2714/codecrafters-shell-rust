use std::collections::HashMap;
use std::env::{current_dir, set_current_dir};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::fd::RawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::str::FromStr;
use std::{env, fs, io};
use std::fmt::Display;
use strum::EnumIter;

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
    pub(crate) managed_fds: Vec<RawFd>,
    pub(crate) managed_child_handles: Vec<Child>,
}

impl Command {

    pub fn add_fds(&mut self, fds: &[RawFd]) {
        self.managed_fds.extend(fds);
    }

    pub fn update_stdout<T: OutputTarget + 'static>(&mut self, stdout: T) {
        self.stdout = Box::new(stdout);
    }
    pub fn update_stderr<T: OutputTarget + 'static>(&mut self, stderr: T) {
        self.stderr = Box::new(stderr);
    }
    pub fn update_stdin<T: InputTarget + 'static>(&mut self, stdin: T) {
        self.stdin = Box::new(stdin);
    }
    pub fn close(&self) {
        unsafe {
            for fd in &self.managed_fds {
                libc::close(*fd);
            }
        }
    }
    pub fn new (cmd: &str, args: Vec<String>) -> Command {
        Command {
            cmd: cmd.to_string(),
            args,
            stdin: Box::new(SimpleInputTarget),
            stdout: Box::new(SimpleOutputTarget),
            stderr: Box::new(SimpleOutputTarget),
            managed_fds: Vec::new(),
            managed_child_handles: Vec::new(),
        }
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

pub trait CommandFn {
    fn execute(&mut self, command: &mut Command) -> Result<i32, String>;
}

#[derive(Hash, Eq, PartialEq, Copy, Clone, EnumIter)]
pub(crate) enum BuiltinCommand {
    Exit,
    Echo,
    Type,
    PWD,
    CD,
    History,
}

impl FromStr for BuiltinCommand {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "exit" => Ok(BuiltinCommand::Exit),
            "echo" => Ok(BuiltinCommand::Echo),
            "type" => Ok(BuiltinCommand::Type),
            "pwd" => Ok(BuiltinCommand::PWD),
            "cd" => Ok(BuiltinCommand::CD),
            "history" => Ok(BuiltinCommand::History),
            _ => {Result::Err(())}
        }
    }
}

impl Display for BuiltinCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            BuiltinCommand::Exit => "exit".to_string(),
            BuiltinCommand::Echo => "echo".to_string(),
            BuiltinCommand::Type => "type".to_string(),
            BuiltinCommand::PWD => "pwd".to_string(),
            BuiltinCommand::CD => "cd".to_string(),
            BuiltinCommand::History => "history".to_string(),
        };
        write!(f, "{}", str)
    }
}

impl BuiltinCommand {
    fn get_command_fn(&self) -> Box<dyn CommandFn> {
        match self {
            BuiltinCommand::Exit => Box::new(Exit),
            BuiltinCommand::Echo => Box::new(Echo),
            BuiltinCommand::Type => Box::new(Type),
            BuiltinCommand::PWD => Box::new(PWD),
            BuiltinCommand::CD => Box::new(CD),
            BuiltinCommand::History => Box::new(History::new())
        }
    }
}

pub struct CommandHandler {
    handler_map: HashMap<BuiltinCommand, Box<dyn CommandFn>>,
    pub history:  History
}

impl CommandHandler {
    pub fn new() -> CommandHandler {
        CommandHandler{handler_map: HashMap::new(), history: History::new()}
    }

    pub fn get_handler(&mut self, command: BuiltinCommand) -> &mut Box<dyn CommandFn> {
        let handler_map = &mut self.handler_map;
        handler_map.entry(command)
            .or_insert_with(|| command.get_command_fn())
    }

    pub fn exec(&mut self, command: &mut Command) -> Result<i32, String> {
        let mut result = Ok(0);
        match command.cmd.parse::<BuiltinCommand>() {
            Ok(cmd) => {
                result = match &cmd {
                    BuiltinCommand::History => self.history.execute(command),
                    _ => self.get_handler(cmd).execute(command)
                }
            }
            Err(_) => {
                let cmd = &*command.cmd;
                let cmd_absolute_path = find_external(&*command.cmd);
                if cmd_absolute_path.len() > 0 {
                    let child = std::process::Command::new(&*command.cmd)
                        .args(command.args.clone())
                        .stdin(command.stdin.to_stdio())
                        .stdout(command.stdout.to_stdio())
                        .stderr(command.stderr.to_stdio())
                        .spawn().expect("unknown error");
                    command.managed_child_handles.push(child);
                } else {
                    println!("{}: command not found", cmd);
                }
            }
        }
        return result;
    }
}

macro_rules! output {
    ($write:expr, $fmt_str:expr, $($args:tt)*) => {{
        writeln!($write, $fmt_str, $($args)*).expect("failed on write");
    }};
}

struct Exit;
impl CommandFn for Exit {
    fn execute(&mut self, _command: &mut Command) -> Result<i32, String> {
        Err(String::from("exit"))
    }
}

struct Echo;
impl CommandFn for Echo {
    fn execute(&mut self, command: &mut Command) -> Result<i32, String> {
        output!(command.stdout, "{}", command.args.join(" "));
        return Ok(0);
    }
}

struct Type;
impl CommandFn for Type {
    fn execute(&mut self, command: &mut Command) -> Result<i32, String> {
        let search_cmd = command.args.join(" ");

        match search_cmd.as_str().parse::<BuiltinCommand>() {
            Ok(_) => {
                output!(command.stdout, "{} is a shell builtin", search_cmd);
            },
            Err(_) => {
                let cmd_absolute_path = find_external(&search_cmd);
                if cmd_absolute_path.len() > 0 {
                    output!(command.stdout, "{} is {}", search_cmd, cmd_absolute_path);
                } else {
                    output!(command.stdout, "{}: not found", search_cmd);
                }
            },
        }
        return Ok(0);
    }
}

struct PWD;
impl CommandFn for PWD {
    fn execute(&mut self, command: &mut Command) -> Result<i32, String> {
        match current_dir() {
            Ok(dir) => output!(command.stdout, "{}", dir.display()),
            Err(e) => panic!("{}", e)
        }
        return Ok(0);
    }
}

struct CD;
impl CommandFn for CD {
    fn execute(&mut self, command: &mut Command) -> Result<i32, String> {
        let args = command.args.clone();
        let target_dir: PathBuf = if args.len() > 0 {
            match args[0].as_str() {
                "~" => env::home_dir().expect("Could not get home dir"),
                _ => PathBuf::from(args[0].as_str())
            }
        } else {
            env::home_dir().expect("Could not get home dir")
        };
        if !target_dir.is_dir() {
            output!(command.stdout, "cd: {}: No such file or directory", target_dir.display());
        } else {
            set_current_dir(target_dir).expect("unknown error");
        }
        return Ok(0);
    }
}

pub struct History {
    history_entries: Vec<String>,
    append_idx: usize,
}
impl History {
    pub fn new() -> History  {
        History{history_entries: Vec::new(), append_idx: 0 }
    }
    pub fn add(&mut self, command: &str) {
        self.history_entries.push(command.to_string());
    }

    fn do_with_env_file(&mut self, run: fn(c: &mut History, path: &Path)) {
        let history_file = env::var("HISTFILE").unwrap_or("".to_string());
        if history_file.len() > 0 {
            run(self, Path::new(&history_file));
        }
    }

    pub fn load_from_env(&mut self) {
        self.do_with_env_file(|h, p| h.read(p));
    }

    pub fn read(&mut self, path: &Path) {
        let mut op = OpenOptions::new();
        op.read(true).write(true).create(true);
        let history_file = Self::open_file(path, &op);
        for line in BufReader::new(history_file).lines() {
            let line = line.unwrap_or("".to_string()).trim().to_string();
            if line.len() > 0 {
                self.history_entries.push(line.to_string());
            }
        }
    }

    fn open_file(path: &Path, open_options: & OpenOptions) -> File {
        let history_file = open_options.open(path)
            .expect(format!("Could not open {}", path.display().to_string()).as_str());
        return history_file;
    }
    pub fn write(&mut self, path: &Path) {
        let mut op = OpenOptions::new();
        op.write(true).create(true);
        let mut history_file = Self::open_file(path, &op);
        for line in self.history_entries.iter() {
            let line = line.trim().to_string();
            if line.len() > 0 {
                history_file.write_all((line.to_owned() + "\n").as_bytes())
                    .expect("failed to write  to history_file");
            }
        }
    }

    pub fn append(&mut self, path: &Path) {
        let mut op = OpenOptions::new();
        op.append(true).create(true);
        let mut history_file = Self::open_file(path, &op);
        let history_entries = if self.append_idx < self.history_entries.len() {
            &self.history_entries[self.append_idx..].to_vec()
        } else {
            &Vec::<String>::new()
        };
        for line in history_entries {
            let line = line.trim().to_string();
            if line.len() > 0 {
                history_file.write_all((line.to_owned() + "\n").as_bytes())
                    .expect("failed to write  to history_file");
            }
        }
        self.append_idx = self.history_entries.len();
    }
}
impl CommandFn for History {
    fn execute(&mut self, command: &mut Command) -> Result<i32, String> {
        let entries = &self.history_entries;

        let arg_1: &str = if command.args.len() > 0 {
            command.args.get(0)
                .map(|s|  s.as_str())
                .unwrap_or("")
        } else { "" };

        fn do_with_file_path(history: &mut History, command: &mut Command, run: fn(c: &mut History, path: &Path)) {
            let path = command.args.get(1)
                .unwrap_or(&"".to_string())
                .parse::<PathBuf>();
            if path.is_ok() {
                run(history, path.unwrap().as_path());
            }
        }

        match arg_1 {
            "-r" => {
                do_with_file_path(self, command, |h, p|  h.read(p));
            },
            "-w" => {
                do_with_file_path(self, command, |h, p|  h.write(p));
            },
            "-a" => {
                do_with_file_path(self, command, |h, p|  h.append(p));
            }
            _ => {
                let print_size: usize = arg_1.parse()
                    .unwrap_or(0);
                let mut result: Vec<String> = Vec::new();
                for (i, entry) in entries.iter().enumerate() {
                    result.push(format!("    {}  {}", i+1, entry).to_string());
                }
                if print_size > 0 && print_size < entries.len() {
                    result = result[(result.len() - print_size)..].to_vec()
                }
                for s in result.iter() {
                    output!(command.stdout, "{}", s);
                }
            }
        }
        return Ok(0);
    }
}
impl Drop for History {
    fn drop(&mut self) {
        self.do_with_env_file(|h, p| h.write(p));
    }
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

