use super::commands::Commands;
pub struct Parser();

enum CommandType{
  SET,
  GET,
  DELETE,
  EXIST,
  KEYS,
  CLEAR,
  INCREMENT,
}

impl CommandType {
  fn from_str(cmd: &str) -> Option<Self> {
    match cmd.to_uppercase().as_str() {
      "SET" => Some(Self::SET),
      "GET" => Some(Self::GET),
      "DELETE" => Some(Self::DELETE),
      "EXIST" => Some(Self::EXIST),
      "KEYS" => Some(Self::KEYS),
      "CLEAR" => Some(Self::CLEAR),
      "INCREMENT" => Some(Self::INCREMENT),
      _ => None,
    }
  }
}
impl Parser {
  pub fn new() -> Self {
    Self()
  }

  pub fn validator(&self, commands: &str) -> bool {
    for cmd_line in commands.lines() {
      let parts: Vec<&str> = cmd_line.trim().split_whitespace().collect();

      if parts.is_empty() {
        continue;
      }

      let cmd = CommandType::from_str(parts[0]);
      match cmd {
        None => return false,
        Some(cmd) => {
          match cmd {
            CommandType::SET => if parts.len() != 3 { return false }
            CommandType::GET => if parts.len() != 2 { return false },
            CommandType::DELETE => if parts.len() != 2 { return false },
            CommandType::EXIST => if parts.len() != 2 { return false },
            CommandType::KEYS => if parts.len() != 1 { return false },
            CommandType::CLEAR => if parts.len() != 1 { return false },
            CommandType::INCREMENT => if parts.len() != 2 { return false },
            }
          }
        }
      }
      true
    }

  pub fn parse(&self, commands_data: &str) -> Result<Vec<Commands>, &'static str> {
    let is_valid = self.validator(commands_data);
    if !is_valid {
      return Err("Not a valid commands");
    }

    let mut result: Vec<Commands> = vec![];
    for cmd_line in commands_data.lines() {
      let parts: Vec<&str> = cmd_line.trim().split_whitespace().collect();
      if parts.is_empty() {
        continue;
      }
      let cmd = CommandType::from_str(parts[0]).unwrap();
      match cmd {
        CommandType::SET => result.push(Commands::Set(parts[1].to_string(), parts[2].to_string())),
        CommandType::GET => result.push(Commands::Get(parts[1].to_string())),
        CommandType::DELETE => result.push(Commands::Delete(parts[1].to_string())),
        CommandType::EXIST => result.push(Commands::Exist(parts[1].to_string())),
        CommandType::KEYS => result.push(Commands::Keys),
        CommandType::CLEAR => result.push(Commands::Clear),
        CommandType::INCREMENT => result.push(Commands::Increment(parts[1].to_string())),
      }
    }
  Ok(result)
  }
}