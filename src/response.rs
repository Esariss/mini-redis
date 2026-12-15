pub enum Response {
    Success,
    Value(String),
    Error(String),
    Null,
}

impl<'a> Response {
    pub fn output(&self) -> String {
        match self {
            Response::Success => "success".to_string(),
            Response::Value(val) => format!("{}", val),
            Response::Error(err) => format!("{}", err),
            Response::Null => "null".to_string(),
        }
    }
}
