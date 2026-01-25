
use std::collections::VecDeque;
use std::fmt;
use std::fmt::{Display, Formatter};

#[derive(Clone)]
enum Token {
    WORD(String),
    REDIRECT(String),
}

impl Token {
    fn is_operator(&self) -> bool {
        matches!(self, Token::REDIRECT(_))
    }
    fn to_string(&self) -> String {
        match self {
            Token::WORD(word) => word.clone(),
            Token::REDIRECT(word) => word.clone(),
        }
    }
}

trait Node: fmt::Display {
    fn print(&self, level: usize) {
        println!("{}{}", " ".repeat(level), self);
        let next_level = level + 1;
        match self.children() {
            Some(nodes) => for node in nodes {
                node.print(next_level);
            },
            None => return,
        }
    }

    fn children(&self) -> Option<Vec<&dyn Node>>;
}

struct CommandNode {
    command: String,
    args: Vec<String>,
}
impl CommandNode {
    fn new(line: Vec<String>) -> CommandNode {
        let command = if line.len() > 0 {line[0].to_string()} else {"".to_string()};
        let args = if line.len() > 1 {line[1..].to_vec()} else { Vec::new()};
        return CommandNode {command, args}
    }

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
    fn children(&self) -> Option<Vec<&dyn Node>> {
        return Option::None;
    }
}
struct FileNode {
    path: String,
}
impl fmt::Display for FileNode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "FILE({})", self.path)
    }
}
impl Node for FileNode {
    fn children(&self) -> Option<Vec<&dyn Node>> {
        return Option::None;
    }
}

struct RedirectNode {
    left: Box<dyn Node>,
    right: Box<dyn Node>,
}

impl Display for RedirectNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "REDIRECT(>)")
    }
}

impl Node for RedirectNode {
    fn children(&self) -> Option<Vec<&dyn Node>> {
        return Option::Some(vec![&*self.left, &*self.right]);
    }
}
impl RedirectNode {
    fn parse(_current_token: Token, left: Box<dyn Node>, right: Box<dyn Node>) -> AstNode {
        AstNode {
            node: Box::new(RedirectNode {left, right }),
        }
    }
}
struct AstNode {
    node: Box<dyn Node>,
}

fn parse_to_ast(tokens: &Vec<Token>) -> AstNode {
    let mut operand_stack: Vec<AstNode> = Vec::new();
    let mut token_queue = VecDeque::new();
    for token in tokens {
    token_queue.push_back(token.clone());
    }
    while let Some(v) = token_queue.pop_front() {
        let node = parse(&mut token_queue, v, &mut operand_stack);
        if let Some(node) = node {
            operand_stack.push(node);
        }
    };
    return operand_stack.pop().unwrap();
}

fn parse(mut token_queue: &mut VecDeque<Token>, v: Token, operand_stack: &mut Vec<AstNode>) -> Option<AstNode> {
    match v {
        Token::WORD(_) => {
            Option::Some(CommandNode::parse(v, &mut token_queue))
        }
        Token::REDIRECT(_) => {
            let left = operand_stack.pop()?;
            let right = token_queue.pop_front()?;
            let right = parse(token_queue, right, operand_stack)?;
            Option::Some(RedirectNode::parse(v, left.node, right.node))
        }
    }
}

fn main() {
    let tokens = vec![
        Token::WORD("echo".to_string()),
        Token::WORD("abc".to_string()),
        Token::WORD("def".to_string()),
        Token::REDIRECT(">".to_string()),
        Token::WORD("b".to_string()),
        Token::REDIRECT(">".to_string()),
        Token::WORD("c".to_string()),
    ];
    parse_to_ast(&tokens).node.print(0);
}
