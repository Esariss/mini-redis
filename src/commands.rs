#[derive(Debug, PartialEq, Eq)]
pub enum Commands {
  Set,
  Get,
  Delete,
  Exist,
  Keys,
  Clear,
  Increment,
}
