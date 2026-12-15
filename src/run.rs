use crate::{
    frontend::{lexer::Lexer, parser::Parser},
    redis_virtual_machine::RedisVirtualMachine,
    response::Response,
    storage::Storage,
};

pub fn run(code: &str, storage: &mut Storage) -> Result<Vec<Response>, String> {
    let mut lexer = Lexer::new(code);
    let tokens = lexer.lex_analysis()?;
    let mut parser = Parser::new(tokens);
    let ast = parser.parse_code()?;
    let mut rvm = RedisVirtualMachine::new(storage);
    rvm.execute(&ast.nodes)
}
