use std::net::TcpStream;

use crate::handlers::echo_handler::handel_echo_request;
use crate::handlers::root_head_handler::root_head_handler;
use crate::handlers::static_files_handler::handel_static_file_request;
use crate::http::enums::HttpMethod;
use crate::http::models::HttpRequest;
use crate::http::request_parser::parse_request;

pub fn handle_connection(stream: TcpStream) {
    // Routes incoming TCP connections to appropriate handlers
    let parsed_request: HttpRequest = parse_request(&stream).unwrap();

    if parsed_request.method == HttpMethod::HEAD && parsed_request.path.raw == "/" {
        root_head_handler(&stream);
        return;
    }

    if parsed_request.path.raw == "/" && parsed_request.method == HttpMethod::GET {
        handel_static_file_request("/staticfile/main.html", &stream, &parsed_request);
    } else if parsed_request.path.raw == "/echo" && parsed_request.method == HttpMethod::GET {
        handel_echo_request(parsed_request, &stream);
    } else if parsed_request.path.raw.starts_with("/staticfile") {
        handel_static_file_request(&parsed_request.path.raw, &stream, &parsed_request);
    } else {
        handel_static_file_request("", &stream, &parsed_request);
    }
}
