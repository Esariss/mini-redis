use super::commands::Commands;

pub struct Parser();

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

      if parts[0].eq_ignore_ascii_case("SET") {
        if parts.len() != 3 {
          return false;
        }
      }
      else if parts[0].eq_ignore_ascii_case("GET") {
        if parts.len() != 2 {
          return false;
        }
      }
      else if parts[0].eq_ignore_ascii_case("DELETE") {
        if parts.len() != 2 {
          return false;
        }
      }
      else if parts[0].eq_ignore_ascii_case("EXIST") {
        if parts.len() != 2 {
          return false;
        }
      }
      else if parts[0].eq_ignore_ascii_case("KEYS") {
        if parts.len() != 1 {
          return false;
        }
      }
      else if parts[0].eq_ignore_ascii_case("CLEAR") {
        if parts.len() != 1 {
          return false;
        }
      }
      else if parts[0].eq_ignore_ascii_case("INCREMENT") {
        if parts.len() != 2 {
          return false;
        }
      }
      else {
        return false;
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
      if parts[0].eq_ignore_ascii_case("SET") {
        result.push(Commands::Set(parts[1].to_string(), parts[2].to_string()));
      }
      else if parts[0].eq_ignore_ascii_case("GET") {
        result.push(Commands::Get(parts[1].to_string()));
      }
      else if parts[0].eq_ignore_ascii_case("DELETE") {
        result.push(Commands::Delete(parts[1].to_string()));
      }
      else if parts[0].eq_ignore_ascii_case("EXIST") {
        result.push(Commands::Exist(parts[1].to_string()));
      }
      else if parts[0].eq_ignore_ascii_case("KEYS") {
        result.push(Commands::Keys);
      }
      else if parts[0].eq_ignore_ascii_case("CLEAR") {
        result.push(Commands::Clear);
      }
      else if parts[0].eq_ignore_ascii_case("INCREMENT") {
        result.push(Commands::Increment(parts[1].to_string()));
      }
    }
  Ok(result)
  }
}