use std::fmt::{Display, Formatter};
use super::super::commands::Commands;
#[derive(PartialEq, Eq, Debug)]
pub enum TokenType {
    Command(Commands),
    Key,
    Value,
    Space,
    SemiColon,
}

impl Display for TokenType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::Command(com) => {
                match com {
                    Commands::Set => write!(f, "Set"),
                    Commands::Get => write!(f, "Get"),
                    Commands::Delete => write!(f, "Delete"),
                    Commands::Exist => write!(f, "Exist"),
                    Commands::Keys => write!(f, "Keys"),
                    Commands::Clear => write!(f, "Clear"),
                    Commands::Increment => write!(f, "Increment"),
                }
            }
            TokenType::Key => write!(f, "Key"),
            TokenType::Value => write!(f, "Value"),
            TokenType::Space => write!(f, "Space"),
            TokenType::SemiColon => write!(f, "SemiColon"),
        }
    }
}

impl TokenType {
    pub fn get_regex(&self) -> &'static str {
        match self {
            TokenType::Command(comm) => {
                match comm {
                    Commands::Set => r"(?i)^set\b",
                    Commands::Get => r"(?i)^get\b",
                    Commands::Delete => r"(?i)^delete\b",
                    Commands::Exist => r"(?i)^exist\b",
                    Commands::Keys => r"(?i)^keys\b",
                    Commands::Clear => r"(?i)^clear\b",
                    Commands::Increment => r"(?i)^increment\b",
                }
            },
            TokenType::Key => r"^[a-zA-Z][a-zA-Z0-9]*",
            TokenType::Value => r"^(?:-[0-9]+|[a-zA-Z0-9]+)",
            TokenType::Space => r"^[\n\t\r ]+",
            TokenType::SemiColon => r"^;",
        }
    }
}

pub const TOKEN_TYPE_LIST: [TokenType; 11] = [
    TokenType::Command(Commands::Set),
    TokenType::Command(Commands::Get),
    TokenType::Command(Commands::Delete),
    TokenType::Command(Commands::Exist),
    TokenType::Command(Commands::Keys),
    TokenType::Command(Commands::Clear),
    TokenType::Command(Commands::Increment),
    TokenType::Key,
    TokenType::Value,
    TokenType::Space,
    TokenType::SemiColon,
];
