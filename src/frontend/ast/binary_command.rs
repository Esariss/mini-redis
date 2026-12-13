use crate::frontend::ast::ExpressionNode;
use crate::frontend::token::Token;

pub struct BinaryCommandNode<'a> {
    pub command: &'a Token<'a>,
    pub left_operand: Box<ExpressionNode<'a>>,
    pub right_operand: Box<ExpressionNode<'a>>,
}

impl<'a> BinaryCommandNode<'a> {
    pub fn new(
        command: &'a Token<'a>,
        left_operand: Box<ExpressionNode<'a>>,
        right_operand: Box<ExpressionNode<'a>>,
    ) -> Self {
        Self {
            command,
            left_operand,
            right_operand,
        }
    }
}
