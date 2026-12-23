use std::collections::HashSet;
use std::net::TcpStream;

use crate::http::enums::HttpStatus;
use crate::http::models::{HttpHeader, HttpResponse};
use crate::http::response_writer::write_response;

pub fn root_head_handler(stream: &TcpStream) { // Handles HEAD requests to root path
    let mut headers: HashSet<HttpHeader> = HashSet::new();

    headers.insert(HttpHeader {
        key: "source".to_string(),
        value: "relay_web_server".to_string(),
    });
    headers.insert(HttpHeader {
        key: "Creator".to_string(),
        value: "mohammad".to_string(),
    });
    headers.insert(HttpHeader {
        key: "Accept-Ranges".to_string(),
        value: "bytes".to_string(),
    });

    let mut response = HttpResponse::new();
    response.status = HttpStatus::Ok;
    response.headers = headers;
    response.body = None;

    if let Err(error) = write_response(&stream, response) {
        eprintln!("Failed to write static file response: {error}");
    }
}
