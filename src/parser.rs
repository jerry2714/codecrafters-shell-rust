use crate::commands;
use crate::parser::Node::{Command, Redirect};
use crate::parser::Token::WORD;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::Error;
use std::os::fd::{AsRawFd, FromRawFd};
use std::process::Stdio;

#[derive(Clone)]
pub enum Token {
    WORD(String),
    REDIRECT(String),
}

impl Token {
    fn is_operator(&self) -> bool {
        matches!(self, Token::REDIRECT(_))
    }
    pub fn to_string(&self) -> String {
        match self {
            Token::WORD(word) => word.clone(),
            Token::REDIRECT(word) => word.clone(),
        }
    }
}

fn parse_command(current_token: &Token, token_vec: &mut VecDeque<Token>) -> commands::Command {
    let command = current_token.to_string();
    let mut args = Vec::new();
    while let Some(v) = token_vec.pop_front() {
        if v.is_operator() {
            token_vec.push_front(v);
            break;
        } else {
            args.push(v.to_string());
        }
    }
    return commands::Command::new(&*command, args);
}

enum Node {
    Command(commands::Command),
    Redirect(String),
    File(String)
}

impl crate::commands::ToStdio for File {
    fn to_stdio(&self) -> Stdio {
        unsafe { Stdio::from_raw_fd(self.as_raw_fd()) }
    }
}

impl commands::OutputTarget for File {
}

fn open_file(redirect_notion: &str, file_path: &str) -> std::io::Result<File> {
    let mut open_options = OpenOptions::new();
    if redirect_notion.ends_with(">>") {
       open_options.create(true).append(true);
    } else {
        open_options.create(true).write(true);
    }
    return open_options.open(file_path);
}

pub fn parse_and_execute(tokens: &Vec<Token>) -> Result<i32, Error> {
    let mut operand_stack: Vec<Node> = Vec::new();
    let mut operator_stack: Vec<Node> = Vec::new();
    let mut token_queue = VecDeque::new();
    for token in tokens {
    token_queue.push_back(token.clone());
    }
    let mut previous_token = WORD("".to_string());
    while let Some(v) = token_queue.pop_front() {
        let node = parse(&mut token_queue, &v, &previous_token);
        if v.is_operator() {
            if !operator_stack.is_empty() {
                let operator = operator_stack.pop().unwrap();
                apply_operator(&mut operand_stack, operator)?;
            }
            operator_stack.push(node);
        } else {
            operand_stack.push(node);
        }
        previous_token = v;
    };
    while let Some(operator) = operator_stack.pop() {
        apply_operator(&mut operand_stack, operator)?;
    }
    let mut result: i32 = 0;
    while let Some(Command(mut command)) = operand_stack.pop() {
        result = command.exec();
    }
    return Ok(result);
}

fn parse_redirect_type(redirect_notation: &str) -> usize {
    let Some(fd_str) = redirect_notation.split(">").next() else {
        return 1;
    };
    return fd_str.parse().unwrap_or(1);
}

fn apply_operator(operand_stack: &mut Vec<Node>, operator: Node) -> Result<(), Error> {
    match operator {
        Redirect(redirect) => {
            let Node::File(file_path) = operand_stack.pop().unwrap() else {
                panic!("The operand should be a file");
            };
            let Node::Command(mut command) = operand_stack.pop().unwrap() else {
                panic!("There is no command in operand_stack.");
            };

            if parse_redirect_type(redirect.as_str()) == 1 {
            command.update_stdout(open_file(&*redirect, file_path.as_str())?);
            } else if parse_redirect_type(redirect.as_str()) == 2 {
                command.update_stderr(open_file(&*redirect, file_path.as_str())?);
            }
            operand_stack.push(Node::Command(command));
        },
        _ => {}
    }
    return Ok(());
}

fn parse(mut token_queue: &mut VecDeque<Token>, v: &Token, previous_token: &Token) -> Node {
    match v {
        Token::WORD(_)  => {
            if let Token::REDIRECT(_) = previous_token {
                Node::File(v.to_string())
            } else {
                Command(parse_command(v, &mut token_queue))
            }
        },
        Token::REDIRECT(redirect_notion) => {
            Node::Redirect(redirect_notion.clone())
        },
    }
}

