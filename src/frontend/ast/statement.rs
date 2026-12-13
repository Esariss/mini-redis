use crate::frontend::ast::ExpressionNode;

pub struct StatementNode<'a>{
  pub nodes: Vec<Box<ExpressionNode<'a>>>,
}

impl<'a> StatementNode<'a> {
  pub fn new() -> StatementNode<'a> {
    let nodes: Vec<Box<ExpressionNode<'a>>> = vec![];
    StatementNode{nodes}
  }
  pub fn push_node(&mut self, node: ExpressionNode<'a>) {
    self.nodes.push(Box::new(node));
  }
}