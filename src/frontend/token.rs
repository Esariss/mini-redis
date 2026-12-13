use crate::frontend::token_type::TokenType;

pub struct Token<'a> {
  pub token_type: &'a TokenType,
  pub pos: usize,
  pub text: &'a str,
}

impl<'a> Token<'a> {
  pub fn new(token_type: &'a TokenType, pos: usize, text: &'a str) -> Self {
    Self {token_type, pos, text}
  }
}