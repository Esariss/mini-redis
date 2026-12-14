pub enum Response {
    Success,
    Value(String),
    Error(String),
    Null
}

impl<'a> Response{
    pub fn output(&self) -> () {
        match self {
            Response::Success => println!("success"),
            Response::Value(val) => println!("{}", val),
            Response::Error(err) => println!("{}", err),
            Response::Null => println!("null"),
        }
    }
}
