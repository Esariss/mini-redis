pub mod unary_command;
pub mod binary_command;
pub mod statement;

use crate::frontend::token::Token;
pub enum ExpressionNode<'a> {
  KeyNode(&'a Token<'a>),
  ValueNode(&'a Token<'a>),
  UnaryCommandNode(unary_command::UnaryCommandNode<'a>),
  BinaryCommandNode(binary_command::BinaryCommandNode<'a>),
  CommandNode(&'a Token<'a>),
  StatementNode(statement::StatementNode<'a>),
}