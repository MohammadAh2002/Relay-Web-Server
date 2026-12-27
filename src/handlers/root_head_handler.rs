use std::net::TcpStream;

use crate::http::enums::HttpStatus;
use crate::http::models::HttpResponse;
use crate::http::response_builder::insert_common_headers;
use crate::http::response_writer::write_response;

pub fn root_head_handler(stream: &TcpStream) {
    // Handles HEAD requests to root path

    let mut response = HttpResponse::new();
    response.status = HttpStatus::Ok;
    response.body = None;

    insert_common_headers(&mut response);

    if let Err(error) = write_response(&stream, response) {
        eprintln!("Failed to write static file response: {error}");
    }
}
