use std::net::TcpStream;

use crate::handlers::echo_handler::handel_echo_request;
use crate::handlers::root_head_handler::root_head_handler;
use crate::handlers::static_files_handler::handel_static_file_request;
use crate::http::enums::methods::HttpMethod;
use crate::http::models::http_request::HttpRequest;
use crate::http::request_parser::parse_request;

pub fn handle_connection(stream: TcpStream) {
    let parsed_request: HttpRequest = parse_request(&stream).unwrap();

    if parsed_request.method == HttpMethod::HEAD && parsed_request.path.raw == "/" {
        root_head_handler(&stream);
        return;
    }

    if parsed_request.method == HttpMethod::GET {
        if parsed_request.path.raw == "/" {
            handel_static_file_request("/staticfile/main.html", &stream);
        } else if parsed_request.path.raw == "/echo" {
            handel_echo_request(parsed_request, &stream);
        } else if parsed_request.path.raw.starts_with("/staticfile") {
            handel_static_file_request(&parsed_request.path.raw, &stream);
        } else {
            handel_static_file_request("", &stream);
        }
    }
}
