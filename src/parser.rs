use crate::commands::CommandEnum;
use libc::{c_int, dup, dup2};
use std::collections::VecDeque;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::fs::{File, OpenOptions};
use std::os::fd::{AsRawFd, RawFd};
use crate::parser::RedirectType::{APPEND, REDIRECT};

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

pub trait Node {
// : fmt::Display {
    // fn print(&self, level: usize) {
    //     println!("{}{}", " ".repeat(level), self);
    //     let next_level = level + 1;
    //     match self.children() {
    //         Some(nodes) => for node in nodes {
    //             node.print(next_level);
    //         },
    //         None => return,
    //     }
    // }
    // fn children(&self) -> Option<Vec<&dyn Node>>;

    fn eval(&mut self) -> i32 {0}
}

struct CommandNode {
    command: String,
    args: Vec<String>,

}
impl CommandNode {

    fn parse(current_token: Token, token_vec: &mut VecDeque<Token>) -> AstNode {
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
        let command_node = CommandNode {command, args};
        return AstNode {node: Box::new(command_node)};
    }
}
impl Display for CommandNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "CMD({} {})", self.command, self.args.join(" "))
    }
}
impl Node for CommandNode {
    // fn children(&self) -> Option<Vec<&dyn Node>> {
    //     return Option::None;
    // }
    fn eval(&mut self) -> i32 {
        let command_str = &self.command;
        let command: CommandEnum = command_str.parse().unwrap();
        let args = &self.args.iter().map(String::as_str).collect::<Vec<&str>>();
        command.exec(command_str.as_str(), args)
    }
}
struct FileNode {
    path: String,
    open_options: OpenOptions,
    file: Option<File>,
}
impl fmt::Display for FileNode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "FILE({})", self.path)
    }
}
impl Node for FileNode {
    // fn children(&self) -> Option<Vec<&dyn Node>> {
    //     return Option::None;
    // }
    fn eval(&mut self) -> i32 {
        let file =  self.open_options
            .open(&self.path)
            .unwrap();
        let fd = file.as_raw_fd();
        self.file = Option::Some(file);
        return fd;
    }
}
impl FileNode {
    fn parse(redirect_notion: &str, file_path: &str) -> AstNode {
        let mut file_node = FileNode {
            path: file_path.to_string(),
            open_options: OpenOptions::new(),
            file: None,
        };
        if redirect_notion.ends_with(">>") {
            file_node.open_options.create(true).append(true);
        } else {
            file_node.open_options.create(true).write(true);
        }
        return AstNode {node: Box::new(file_node)};
    }
}

struct RedirectNode {
    redirect_notation: String,
    left: Box<dyn Node>,
    right: Box<dyn Node>,
}

enum RedirectType {
    REDIRECT,
    APPEND,
}

impl Display for RedirectNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "REDIRECT(>)")
    }
}

impl Node for RedirectNode {
    // fn children(&self) -> Option<Vec<&dyn Node>> {
    //     return Option::Some(vec![&*self.left, &*self.right]);
    // }
    fn eval(&mut self) -> i32 {
        let fd = self.right.eval();
        let source_fd = self.source_fd();

        let stdout_backup = unsafe { dup(source_fd) };
        unsafe { dup2(fd, source_fd) };
        let result = self.left.eval();
        unsafe { dup2(stdout_backup, source_fd); }
        return result;
    }
}
impl RedirectNode {
    fn parse(current_token: Token, left: Box<dyn Node>, right: Box<dyn Node>) -> AstNode {
        AstNode {
            node: Box::new(RedirectNode { redirect_notation: current_token.to_string(), left, right }),
        }
    }
    fn source_fd(&self) -> c_int {
        let Some(fd_str) = self.redirect_notation.split(">").next() else {
            return 1;
        };
        return fd_str.parse().unwrap_or(1);
    }
}
pub struct AstNode {
    node: Box<dyn Node>,
}
impl AstNode {
    pub fn eval(&mut self) -> i32 {
        self.node.eval()
    }
}

pub fn parse_to_ast(tokens: &Vec<Token>) -> Option<AstNode> {
    let mut operand_stack: Vec<AstNode> = Vec::new();
    let mut token_queue = VecDeque::new();
    for token in tokens {
    token_queue.push_back(token.clone());
    }
    while let Some(v) = token_queue.pop_front() {
        let node = parse(&mut token_queue, v, &mut operand_stack, &Token::WORD("".to_string()));
        if let Some(node) = node {
            operand_stack.push(node);
        }
    };
    return operand_stack.pop();
}

fn parse(mut token_queue: &mut VecDeque<Token>, v: Token, operand_stack: &mut Vec<AstNode>, previous_token: &Token) -> Option<AstNode> {
    match &v {
        Token::WORD(w) => {
            if let Token::REDIRECT(r) = previous_token {
                Option::Some(FileNode::parse(r, w))
            } else {
                Option::Some(CommandNode::parse(v, &mut token_queue))
            }
        }
        Token::REDIRECT(_) => {
            let left = operand_stack.pop()?;
            let right = token_queue.pop_front()?;
            let right = parse(token_queue, right, operand_stack, &v)?;
            Option::Some(RedirectNode::parse(v, left.node, right.node))
        }
    }
}

// fn test() {
//     let tokens = vec![
//         Token::WORD("echo".to_string()),
//         Token::WORD("abc".to_string()),
//         Token::REDIRECT(">".to_string()),
//         Token::WORD("def".to_string()),
//         Token::REDIRECT(">".to_string()),
//         Token::WORD("b".to_string()),
//         // Token::WORD("c".to_string()),
//     ];
//     parse_to_ast(&tokens).unwrap().node.print(0);
// }
