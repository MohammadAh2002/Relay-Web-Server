use std::collections::HashSet;
use std::net::TcpStream;

use crate::http::enums::status_code::HttpStatus;
use crate::http::models::http_header::HttpHeader;
use crate::http::models::http_response::HttpResponse;
use crate::http::respone_writer::write_respone;

pub fn root_head_handler(stream: &TcpStream) {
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

    if let Err(error) = write_respone(&stream, response) {
        eprintln!("Failed to write static file response: {error}");
    }
}
