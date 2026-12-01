#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;

pub fn mock_tcp_stream(request: &str) -> TcpStream {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let request = request.to_string();

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();

        stream.write_all(request.as_bytes()).unwrap();
    });

    TcpStream::connect(address).unwrap()
}

pub fn mock_tcp_stream_read() -> (TcpStream, mpsc::Receiver<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();

        let mut buf = Vec::new();
        stream.read_to_end(&mut buf).unwrap();

        tx.send(buf).unwrap();
    });

    (TcpStream::connect(address).unwrap(), rx)
}
