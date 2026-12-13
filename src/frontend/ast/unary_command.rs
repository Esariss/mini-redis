use crate::frontend::ast::ExpressionNode;
use crate::frontend::token::Token;

pub struct UnaryCommandNode<'a> {
  pub command: &'a Token<'a>,
  pub operand: Box<ExpressionNode<'a>>
}

impl<'a> UnaryCommandNode<'a> {
  pub fn new(command: &'a Token<'a>, operand: ExpressionNode<'a>) -> Self {
    let operand = Box::new(operand);
    Self { command, operand }
  }
}

