use crate::parser::Parser;
use crate::storage::Storage;

#[derive(Debug, PartialEq)]
pub enum Commands {
  Set(String, String),
  Get(String),
  Delete(String),
  Exist(String),
  Keys,
  Clear,
  Increment(String),
}
#[derive(Debug, PartialEq)]
pub enum Response {
  Success(),
  Value(String),
  Keys(Vec<String>),
  None,
  Error(String),
}
impl Commands {
  pub fn run(commands: &str, storage: &mut Storage) -> Result<Vec<Response>, &'static str> {
    let parser = Parser::new();
    let parser_res = parser.parse(commands);
    let mut commands_output: Vec<Response> = vec![];
    match parser_res {
      Ok(res) => {
        for cmd in res {
          match cmd {
            Commands::Set(key, val) => {
              storage.set(&*key, &*val);
              commands_output.push(Response::Success());
            }
            Commands::Get(key) => {
              let res = storage.get(&*key);
              match res {
                Some(val) => {
                  commands_output.push(Response::Value(val.clone()));
                }
                None => {
                  commands_output.push(Response::None);
                }
              }
            }
            Commands::Delete(key) => {
              let res = storage.delete(&*key);
              match res {
                Ok(_) => {
                  commands_output.push(Response::Success());
                }
                Err(err) => {
                  commands_output.push(Response::Error(err.to_string()));
                }
              }
            }
            Commands::Exist(key) => {
              let res = storage.exist(&*key);
              match res {
                Some(_) => {
                  commands_output.push(Response::Success());
                }
                None => {
                  commands_output.push(Response::None);
                }
              }
            }
            Commands::Keys => {
              let res = storage.keys();
              commands_output.push(Response::Keys(res));
            }
            Commands::Clear => {
              storage.  clear(); 
              commands_output.push(Response::Success());
            }
            Commands::Increment(key) => {
              let res = storage.increment(&*key);
              match res {
                Ok(_) => {
                  commands_output.push(Response::Success());
                }
                Err(err) => {
                  commands_output.push(Response::Error(err.to_string()));
                }
              }
            }
          }
        }
      }
      Err(e) => {
        return Err(e)
      }
    }
    Ok(commands_output)
  }
}

impl Response {
  pub fn to_bytes(&self) -> Vec<u8> {
    match self {
      Response::Success() => "OK\n".as_bytes().to_vec(),

      Response::Value(value) => {
        format!("{}\n", value).into_bytes()
      }

      Response::Keys(keys) => {
        format!("{}\n", keys.join(" ")).into_bytes()
      }

      Response::None => "(nil)\n".as_bytes().to_vec(),

      Response::Error(err) => {
        format!("ERROR: {}\n", err).into_bytes()
      }
    }
  }
}