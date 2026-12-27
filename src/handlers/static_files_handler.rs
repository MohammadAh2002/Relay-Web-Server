use std::net::TcpStream;

use crate::http::cache::handle_cache_request;
use crate::http::enums::{HttpMethod, HttpStatus};
use crate::http::models::{HttpHeader, HttpRequest, HttpResponse};
use crate::http::response_builder::insert_common_headers;
use crate::http::response_writer::write_response;
use crate::webroot::webroothandler::serve_file;

use crate::http::range::handle_range_request;

use crate::http::content_type::insert_content_type;

const INDEX_URI: &str = "static_files/main.html";
const NOT_FOUND_URI: &str = "static_files/404.html";

pub fn handel_static_file_request(path: &str, stream: &TcpStream, request: &HttpRequest) {
    // Main handler for static file requests
    let file_uri = resolve_file_uri(path);

    let (status, uri, body) = match serve_file(&file_uri) {
        Ok(body) => (HttpStatus::Ok, file_uri, body),
        Err(_) => {
            let body = serve_file(NOT_FOUND_URI).unwrap_or_default();
            (HttpStatus::NotFound, NOT_FOUND_URI.to_string(), body)
        }
    };

    let mut response = initialize_response(status);

    insert_common_headers(&mut response);

    match request.method {
        HttpMethod::GET => {
            if response.status == HttpStatus::Ok {
                handle_get_request(&mut response, request, &uri, &body);
            } else {
                send_full_body(&mut response, &uri, &body);
            }
        }
        HttpMethod::HEAD => build_head_response(&mut response, &uri, &body),
        _ => {
            response.status = HttpStatus::BadRequest;
            response.body = None;
        }
    }

    if let Err(error) = write_response(stream, response) {
        eprintln!("Failed to write static file response: {error}");
    }
}

pub fn initialize_response(status: HttpStatus) -> HttpResponse {
    let mut response = HttpResponse::new();

    response.status = status;

    response
}

pub fn handle_get_request(
    response: &mut HttpResponse,
    request: &HttpRequest,
    uri: &str,
    body: &[u8],
) {
    // Handles GET requests with Range header support per RFC 7233

    let cache_handled = handle_cache_request(response, request, uri, body);

    if cache_handled {
        return;
    }

    let range_handled = handle_range_request(response, request, uri, body);

    if range_handled {
        return;
    }

    send_full_body(response, uri, body);
}
pub fn build_head_response(response: &mut HttpResponse, uri: &str, body: &[u8]) {
    insert_content_type(response, uri);

    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: body.len().to_string(),
    });

    response.body = None;
}

pub fn send_full_body(response: &mut HttpResponse, uri: &str, body: &[u8]) {
    insert_content_type(response, uri);
    response.headers.insert(HttpHeader {
        key: "Content-Length".to_string(),
        value: body.len().to_string(),
    });
    response.body = Some(body.to_vec());
}
pub fn resolve_file_uri(path: &str) -> String {
    match path.strip_prefix("/staticfile") {
        Some("") | Some("/") => INDEX_URI.to_string(),
        Some(rest) => format!("static_files/{}", rest.trim_start_matches('/')),
        None => String::new(),
    }
}
