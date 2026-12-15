use crate::commands::Commands;
use crate::frontend::ast::ExpressionNode;
use crate::frontend::token::Token;
use crate::frontend::token_type::TokenType;
use crate::response::{Response};
use crate::storage::Storage;

pub struct RedisVirtualMachine<'a> {
    storage: &'a mut Storage,
}

impl<'a> RedisVirtualMachine<'a> {
    pub fn new(storage: &'a mut Storage) -> Self {
        Self {storage}
    }

    pub fn execute(&mut self, nodes: &Vec<Box<ExpressionNode>>) -> Result<Vec<Response>, String> {
        let mut responses = Vec::with_capacity(nodes.len());

        for node in nodes {
            let response = self.run(node);
            match response {
                Response::Error(err) => return Err(err),
                _ => responses.push(response)
            }
            
        }
        Ok(responses)
    }

    fn run(&mut self, node: &ExpressionNode) -> Response {
        match node {
            ExpressionNode::CommandNode(token) => match command_of(token) {
                Commands::Keys => {
                    let keys = self.storage.keys();
                    if keys.is_empty() {
                        Response::Null
                    } else {
                        Response::Value(keys.join(" "))
                    }
                }
                Commands::Clear => {
                    self.storage.clear();
                    Response::Success
                }
                _ => unreachable!("парсер выдаёт CommandNode только для KEYS и CLEAR"),
            },

            ExpressionNode::UnaryCommandNode(n) => {
                let key = operand_text(&n.operand);

                match command_of(&n.command) {
                    Commands::Get => self
                        .storage
                        .get(key)
                        .map_or(Response::Null, |v| Response::Value(v.to_string())),

                    Commands::Delete => match self.storage.delete(key) {
                        Ok(_) => Response::Success,
                        Err(_) => Response::Null,
                    },

                    Commands::Exist => {
                        let text = if matches!(self.storage.exist(key), Some(true)) {
                            "ключ существует"
                        } else {
                            "ключа не существует"
                        };
                        Response::Value(text.to_string())
                    }

                    Commands::Increment => match self.storage.increment(key) {
                        Ok(_) => Response::Success,
                        Err(err) => Response::Error(err.to_string()),
                    },

                    _ => unreachable!(
                        "парсер выдаёт UnaryCommandNode только для GET, DEL, EXISTS, INCR"
                    ),
                }
            }

            ExpressionNode::BinaryCommandNode(n) => match command_of(&n.command) {
                Commands::Set => {
                    let key = operand_text(&n.left_operand);
                    let value = operand_text(&n.right_operand);
                    self.storage.set(key, value);
                    Response::Success
                }
                _ => unreachable!("парсер выдаёт BinaryCommandNode только для SET"),
            },

            ExpressionNode::KeyNode(_)
            | ExpressionNode::ValueNode(_)
            | ExpressionNode::StatementNode(_) => 
                unreachable!("на верхнем уровне программы парсер оставляет только команды")
            
        }
    }
}
fn command_of<'a>(token: &Token<'a>) -> &'a Commands {
    match token.token_type {
        TokenType::Command(cmd) => cmd,
        _ => unreachable!("парсер гарантирует, что здесь токен команды"),
    }
}

fn operand_text<'a>(node: &ExpressionNode<'a>) -> &'a str {
    match node {
        ExpressionNode::KeyNode(token) | ExpressionNode::ValueNode(token) => token.text,
        _ => unreachable!("парсер гарантирует, что операнд это ключ или значение"),
    }
}
