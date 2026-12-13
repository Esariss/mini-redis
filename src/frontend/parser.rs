use crate::commands::Commands;
use crate::frontend::ast::ExpressionNode;
use crate::frontend::ast::binary_command;
use crate::frontend::ast::statement::StatementNode;
use crate::frontend::ast::unary_command;
use crate::frontend::token::Token;
use crate::frontend::token_type::{TOKEN_TYPE_LIST, TokenType};

pub struct Parser<'a> {
    pub tokens: Vec<&'a Token<'a>>,
    pub pose: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<&'a Token<'a>>) -> Self {
        Self { tokens, pose: 0 }
    }

    pub fn match_token(&mut self, expected: &[TokenType]) -> Option<&'a Token<'a>> {
        let token = self.tokens.get(self.pose)?;

        if expected.contains(&token.token_type) {
            self.pose += 1;
            return Some(token);
        }
        None
    }

    pub fn require_token(&mut self, expected: &[TokenType]) -> Result<&'a Token<'a>, String> {
        let res = self.match_token(&expected);
        if let Some(token) = &res {
            return Ok(*token);
        }
        Err(format!(
            "ожидалось {} на позиции {}.",
            expected[0], self.pose
        ))
    }

    pub fn parse_code(&mut self) -> Result<StatementNode<'a>, String> {
        let mut root = StatementNode::new();

        while self.pose < self.tokens.len() {
            let expression = self.parse_expression()?;
            self.require_token(&[TokenType::SemiColon])?;
            root.nodes.push(Box::new(expression));
        }
        Ok(root)
    }

    fn parse_expression(&mut self) -> Result<ExpressionNode<'a>, String> {
        let command = self.parse_command()?;
        todo!();
    }
    fn parse_command(&mut self) -> Result<ExpressionNode<'a>, String> {
        let command_require = self.require_token(&TOKEN_TYPE_LIST[0..7])?;
        match command_require.token_type {
            TokenType::Command(coma) => {
                if let Commands::Set = &coma {
                    let left_operand = self.parse_key()?;
                    let right_operand = self.parse_val()?;
                    return Ok(ExpressionNode::BinaryCommandNode(
                        binary_command::BinaryCommandNode::new(
                            command_require,
                            Box::new(left_operand),
                            Box::new(right_operand),
                        ),
                    ));
                }
                if let Commands::Keys | Commands::Clear = &coma {
                    return Ok(ExpressionNode::CommandNode(command_require));
                }

                let key = self.parse_key()?;
                Ok(ExpressionNode::UnaryCommandNode(
                    unary_command::UnaryCommandNode::new(command_require, key),
                ))
            }
            _ => Err(format!(
                "на позиции {} должна быть унарная или бинарная команда, кернел паник",
                self.pose
            )),
        }
    }
    fn parse_key(&mut self) -> Result<ExpressionNode<'a>, String> {
        let key = self.require_token(&[TokenType::Key])?;
        Ok(ExpressionNode::KeyNode(key))
    }
    fn parse_val(&mut self) -> Result<ExpressionNode<'a>, String> {
        let value = self.require_token(&[TokenType::Value])?;
        Ok(ExpressionNode::ValueNode(value))
    }
}
