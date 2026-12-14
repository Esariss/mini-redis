use crate::commands::Commands;
use crate::frontend::ast::ExpressionNode;
use crate::frontend::ast::binary_command;
use crate::frontend::ast::statement::StatementNode;
use crate::frontend::ast::unary_command;
use crate::frontend::token::Token;
use crate::frontend::token_type::TokenType;

pub struct Parser<'a> {
    pub tokens: Vec<&'a Token<'a>>,
    pub pos: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<&'a Token<'a>>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn match_token(&mut self, expected: &[TokenType]) -> Option<&'a Token<'a>> {
        let token = self.tokens.get(self.pos)?;

        if expected.contains(&token.token_type) {
            self.pos += 1;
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
            expected[0], self.pos
        ))
    }

    pub fn parse_code(&mut self) -> Result<StatementNode<'a>, String> {
        let mut root = StatementNode::new();

        while self.pos < self.tokens.len() {
            let command = self.parse_command()?;
            self.require_token(&[TokenType::SemiColon])?;
            root.nodes.push(Box::new(command));
        }
        Ok(root)
    }

    fn parse_command(&mut self) -> Result<ExpressionNode<'a>, String> {
        let command_require = self.require_token(&[
            TokenType::Command(Commands::Set),
            TokenType::Command(Commands::Get),
            TokenType::Command(Commands::Delete),
            TokenType::Command(Commands::Exist),
            TokenType::Command(Commands::Keys),
            TokenType::Command(Commands::Clear),
            TokenType::Command(Commands::Increment),
        ])?;
        match command_require.token_type {
            TokenType::Command(coma) => match &coma {
                Commands::Set => {
                    let left_operand = self.parse_key()?;
                    let right_operand = self.parse_val()?;
                    Ok(ExpressionNode::BinaryCommandNode(
                        binary_command::BinaryCommandNode::new(
                            command_require,
                            Box::new(left_operand),
                            Box::new(right_operand),
                        ),
                    ))
                }
                Commands::Keys | Commands::Clear => {
                    Ok(ExpressionNode::CommandNode(command_require))
                }
                _ => {
                    let key = self.parse_key()?;
                    Ok(ExpressionNode::UnaryCommandNode(
                        unary_command::UnaryCommandNode::new(command_require, key),
                    ))
                }
            },
            _ => Err(format!(
                "на позиции {} должна быть унарная или бинарная команда, кернел паник",
                self.pos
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
