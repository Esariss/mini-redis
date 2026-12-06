#[cfg(test)]
mod tests{
  use mini_redis::parser::*;
  use mini_redis::commands::Commands;

  #[test]
  fn test_parser_validator() {
    let parser = Parser::new();
    let command = "SET name boka\nDELETE name\nEXIST name\n\n\n\n\n\n EXIST name\n";
    let result: bool = parser.validator(command);
    assert!(result);
  }

  #[test]
  fn test_parser_validator_not_past() {
    let parser = Parser::new();
    let command = "SET name \nDELETE name\nEXIST name\n\n\n\n\n\n EXIST name\n";
    let result: bool = parser.validator(command);
    assert!(!result);
  }

  #[test]
  fn test_parser_validator_not_past2() {
    let parser = Parser::new();
    let command = "SET name\nDEETE name\nEXIST name\n\n\n\n\n\n EXIST name\n";
    let result: bool = parser.validator(command);
    assert!(!result);
  }


  #[test]
  fn test_parsing(){
    let parser = Parser::new();
    let data = "SET name boka\nDELETE name\nEXIST name\n\n\n\n\n\n EXIST name\n";
    let expected_result: Vec<Commands> = vec![
      Commands::Set("name".to_string(), "boka".to_string()),
      Commands::Delete("name".to_string()),
      Commands::Exist("name".to_string()),
      Commands::Exist("name".to_string()),
    ];
    assert_eq!(parser.parse(data).unwrap(), expected_result);
  }
  #[test]
  fn test_parsing_must_error() {
    let parser = Parser::new();
    let data = "ST name boka\nDELETE name\nEXIST name\n\n\n\n\n\n EXIST name\n";
    assert_eq!(parser.parse(data), Err("Not a valid commands"));
  }
  #[test]
  fn test_parsing_must_error_2() {
    let parser = Parser::new();
    let data = "SET name\nDELETE name\nEXIST name\n\n\n\n\n\n EXIST name\n";
    assert_eq!(parser.parse(data), Err("Not a valid commands"));
  }
}