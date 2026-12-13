#[cfg(test)]
mod test {
  use mini_redis::commands::Commands;
  use mini_redis::frontend::lexer::*;
  use mini_redis::frontend::token_type::TokenType;

  #[test]
  fn test_command_key_value() {
    let mut lexer = Lexer::new("SeT name121 bok3a;");
    let res = lexer.lex_analysis().unwrap();

    assert_eq!(*res[0].token_type, TokenType::Command(Commands::Set));
    assert_eq!(*res[1].token_type, TokenType::Key);
    assert_eq!(*res[2].token_type, TokenType::Value);
    assert_eq!(*res[3].token_type, TokenType::SemiColon);

    assert_eq!(res[0].text, "SeT");
    assert_eq!(res[1].text, "name121");
    assert_eq!(res[2].text, "bok3a");
  }

  #[test]
  fn test_should_err() {
    let mut lexer = Lexer::new("12");
    let res = lexer.lex_analysis();
    assert!(res.is_err());
  }
}