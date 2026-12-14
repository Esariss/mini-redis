#[cfg(test)]
mod tests {
    use mini_redis::commands::Commands;
    use mini_redis::frontend::parser::Parser;
    use mini_redis::frontend::token::Token;
    use mini_redis::frontend::token_type::TokenType;

    fn token<'a>(token_type: &'a TokenType, pose: usize, text: &'a str) -> Token<'a> {
        Token::new(token_type, pose, text)
    }

    #[test]
    fn parse_empty_code() {
        let tokens: Vec<Token> = vec![];
        let refs: Vec<&Token> = tokens.iter().collect();

        let mut parser = Parser::new(refs);
        let result = parser.parse_code();

        assert!(result.is_ok());
        assert_eq!(parser.pose, 0);
    }

    #[test]
    fn parse_keys_command() {
        let tokens = vec![
            token(&TokenType::Command(Commands::Keys), 0, "KEYS"),
            token(&TokenType::SemiColon, 4, ";"),
        ];

        let refs: Vec<&Token> = tokens.iter().collect();
        let mut parser = Parser::new(refs);

        let result = parser.parse_code();

        assert!(result.is_ok());
        assert_eq!(parser.pose, 2);
    }

    #[test]
    fn parse_clear_command() {
        let tokens = vec![
            token(&TokenType::Command(Commands::Clear), 0, "CLEAR"),
            token(&TokenType::SemiColon, 5, ";"),
        ];

        let refs: Vec<&Token> = tokens.iter().collect();
        let mut parser = Parser::new(refs);

        assert!(parser.parse_code().is_ok());
    }

    #[test]
    fn missing_semicolon_returns_error() {
        let tokens = vec![token(&TokenType::Command(Commands::Keys), 0, "KEYS")];

        let refs: Vec<&Token> = tokens.iter().collect();
        let mut parser = Parser::new(refs);

        assert!(parser.parse_code().is_err());
    }

    #[test]
    fn unknown_token_returns_error() {
        let tokens = vec![
            token(&TokenType::Value, 0, "123"),
            token(&TokenType::SemiColon, 3, ";"),
        ];

        let refs: Vec<&Token> = tokens.iter().collect();
        let mut parser = Parser::new(refs);

        assert!(parser.parse_code().is_err());
    }

    #[test]
    fn multiple_commands_parse_successfully() {
        let tokens = vec![
            token(&TokenType::Command(Commands::Keys), 0, "KEYS"),
            token(&TokenType::SemiColon, 4, ";"),
            token(&TokenType::Command(Commands::Clear), 6, "CLEAR"),
            token(&TokenType::SemiColon, 11, ";"),
        ];

        let refs: Vec<&Token> = tokens.iter().collect();
        let mut parser = Parser::new(refs);

        assert!(parser.parse_code().is_ok());
        assert_eq!(parser.pose, 4);
    }
}
