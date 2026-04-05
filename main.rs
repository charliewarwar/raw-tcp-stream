use std::net::{TcpListener, TcpStream};
use std::io::Read;

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0u8; 1024];
    let mut total_message = Vec::new();

    loop {
        let bytes_read = stream.read(&mut buffer).unwrap();

        if bytes_read == 0 {
            break;
        }
        total_message.extend_from_slice(&buffer[..bytes_read]);
    }
    let message = String::from_utf8_lossy(&total_message);
    println!("Received: {}", message);
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:9000").unwrap();
    println!("Server listening on port 9000");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_connection(stream),
            Err(e) => eprintln!("Connection failed: {}", e),
        }
    }
}
