use crate::http::enums::HttpStatus;
use crate::http::models::{HttpHeader, HttpRequest, HttpResponse};
use crate::http::response_writer::write_response;
use std::collections::HashSet;
use std::net::TcpStream;

pub fn handel_echo_request(parsed_request: HttpRequest, stream: &TcpStream) { // Echoes request body back to client
    let HttpRequest { headers, body, .. } = parsed_request;

    let mut headers: HashSet<HttpHeader> = headers;

    headers.retain(|header| {
        !header.key.eq_ignore_ascii_case("Transfer-Encoding")
            && !header.key.eq_ignore_ascii_case("Content-Length")
    });

    headers.insert(HttpHeader {
        key: "source".to_string(),
        value: "relay_web_server".to_string(),
    });

    let body = body.and_then(|b| b.body);

    if let Some(bytes) = &body {
        headers.insert(HttpHeader {
            key: "Content-Length".to_string(),
            value: bytes.len().to_string(),
        });
    }

    let mut response = HttpResponse::new();
    response.status = HttpStatus::Ok;
    response.headers = headers;
    response.body = body;

    if let Err(error) = write_response(stream, response) {
        eprintln!("Failed to write echo response: {error}");
    }
}
