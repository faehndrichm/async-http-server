pub mod request;

use std::net::SocketAddr;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::request::HTTPMethod::{CONNECT, DELETE, GET, HEAD, OPTIONS, PATCH, POST, PUT, TRACE};
use crate::request::HTTPRequest;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();

    loop {
        let (socket, addr) = listener.accept().await.unwrap();
        tokio::spawn(async move {
            process_connection(socket, addr).await;
        });
    }
}

async fn process_connection(mut socket: TcpStream, addr: SocketAddr) {
    println!("Accepted connection from {}", addr);

    let mut buf = Vec::new();
    socket.read_buf(&mut buf).await.unwrap();
    let request_string = String::from_utf8_lossy(&buf);

    let response = match HTTPRequest::parse(&request_string) {
        GET(req) => "Handling GET request",
        POST(req) => todo!(),
        PUT(req) => todo!(),
        DELETE(req) => todo!(),
        HEAD(req) => todo!(),
        OPTIONS(req) => todo!(),
        PATCH(req) => todo!(),
        TRACE(req) => todo!(),
        CONNECT(req) => todo!(),
    };

    socket.write_all(response.as_bytes()).await.unwrap();
}
