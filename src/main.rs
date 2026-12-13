use mini_redis::storage::Storage;
//use mini_redis::tcp_server::Server;

fn main() -> () /*std::io::Result<()>*/ {
    let mut storage = Storage::new();
    //let mut server = Server::new("127.0.0.1:6379", &mut storage)?;

    println!("Server started");

    //server.run()
}
