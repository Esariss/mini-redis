use crate::frontend::token::Token;
use crate::frontend::token_type::{TOKEN_TYPE_LIST, TokenType};
use regex::Regex;

pub struct Lexer<'a> {
    pub code: &'a str,
    pos: usize,
    tokens: Vec<Token<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(code: &'a str) -> Self {
        Self {
            code,
            pos: 0,
            tokens: Vec::new(),
        }
    }

    pub fn lex_analysis(&mut self) -> Result<Vec<&Token<'a>>, String> {
        while self.next_token()? {}
        Ok(self
            .tokens
            .iter()
            .filter(|t| *t.token_type != TokenType::Space)
            .collect())
    }

    pub fn next_token(&mut self) -> Result<bool, String> {
        if self.pos >= self.code.len() {
            return Ok(false);
        }
        let key: bool = self.tokens
            .iter()
            .rev()
            .find(|t| *t.token_type != TokenType::Space)
            .is_some_and(|t| *t.token_type == TokenType::Key);

        let sub_str = &self.code[self.pos..];
        for token_type in TOKEN_TYPE_LIST.iter() {
            let re = Regex::new(TokenType::get_regex(token_type)).unwrap();
            if let Some(find) = re.find(sub_str) {
                let token= if key && token_type == &TokenType::Key {
                  Token::new(&TokenType::Value, self.pos, find.as_str())
                } else {
                  Token::new(token_type, self.pos, find.as_str())
                };

                self.tokens.push(token);
                self.pos += find.end();
                return Ok(true);
            }
        }
        Err(format!(
            "на позиции {} произошла синтаксическая ошибка",
            self.pos
        ))
    }
}
