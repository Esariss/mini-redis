pub enum Response<'a> {
    Success,
    Value(&'a str),
    Error(&'a str),
}

impl<'a> Response<'a> {
    pub fn output(&self) -> () {
        match self {
            Response::Success => println!("succes"),
            Response::Value(val) => println!("{}", val),
            Response::Error(err) => println!("{}", err),
        }
    }
}
