#![allow(dead_code)]

use relay_web_server::http::enums::parse_errors::HttpParsingErrors;
use relay_web_server::http::models::http_request::HttpRequest;
use relay_web_server::http::request_parser;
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

pub fn mock_tcp_stream_pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let client = TcpStream::connect(address).unwrap();
    let (server, _) = listener.accept().unwrap();

    (client, server)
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

pub fn parse_request(raw_request: &str) -> Result<HttpRequest, HttpParsingErrors> {
    let stream = mock_tcp_stream(raw_request);
    request_parser::parse_request(&stream)
}

pub fn with_mock_stream<F, T>(handler: F) -> (T, String)
where
    F: FnOnce(&TcpStream) -> T,
{
    let (stream, rx) = mock_tcp_stream_read();

    let result = handler(&stream);

    drop(stream);

    let output = String::from_utf8(rx.recv().unwrap()).unwrap();

    (result, output)
}

pub fn capture_response<F>(handler: F) -> String
where
    F: FnOnce(&TcpStream),
{
    with_mock_stream(handler).1
}
