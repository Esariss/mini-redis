//use std::io::{BufRead, BufReader, Write};
//use std::net::{TcpListener, TcpStream};
//
//use crate::commands::Commands;
//use crate::storage::Storage;
//
//pub struct Server<'a> {
//  listener: TcpListener,
//  storage: &'a mut Storage,
//}
//
//impl<'a> Server<'a> {
//  pub fn new(address: &str, storage: &'a mut Storage) -> std::io::Result<Self> {
//    let listener = TcpListener::bind(address)?;
//
//    Ok(Self { listener, storage })
//  }
//
//  pub fn run(&mut self) -> std::io::Result<()> {
//    loop {
//      match self.listener.accept() {
//        Ok((stream, _addr)) => {
//          if let Err(err) = self.handle_client(stream) {
//            eprintln!("Client error: {err}");
//          }
//        }
//        Err(err) => {
//          eprintln!("Connection error: {err}");
//        }
//      }
//    }
//  }
//
//  fn handle_client(&mut self, mut stream: TcpStream) -> std::io::Result<()> {
//    let mut reader = BufReader::new(stream.try_clone()?);
//
//    loop {
//      let mut request = String::new();
//
//      let bytes = reader.read_line(&mut request)?;
//
//      if bytes == 0 {
//        break;
//      }
//
//      let responses = Commands::run(
//        request.as_str(),
//        &mut *self.storage,
//      );
//      match responses {
//        Ok(responses) => {
//          for response in responses {
//            let bytes = response.to_bytes();
//            stream.write_all(&bytes)?;
//          }
//        }
//        Err(err) => {
//          stream.write_all(err.to_string().as_bytes())?;
//        }
//      }
//
//
//    }
//
//    Ok(())
//  }
//}