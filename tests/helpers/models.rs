#![allow(dead_code)]

use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::models::http_header::HttpHeader;
use relay_web_server::http::models::http_response::HttpResponse;
use std::collections::HashSet;

pub fn header(key: &str, value: &str) -> HttpHeader {
    HttpHeader {
        key: key.to_string(),
        value: value.to_string(),
    }
}

pub fn response(
    status: HttpStatus,
    headers: HashSet<HttpHeader>,
    body: Option<Vec<u8>>,
) -> HttpResponse {
    HttpResponse {
        status,
        headers,
        body,
    }
}
