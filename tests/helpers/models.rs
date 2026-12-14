#![allow(dead_code)]

use relay_web_server::http::enums::methods::HttpMethod;
use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::models::http_header::HttpHeader;
use relay_web_server::http::models::http_request::HttpRequest;
use relay_web_server::http::models::http_response::HttpResponse;
use relay_web_server::http::models::parsed_path::ParsedPath;
use relay_web_server::http::models::parsed_request_body::ParsedRequestBody;
use std::collections::HashSet;

pub fn header(key: &str, value: &str) -> HttpHeader {
    HttpHeader {
        key: key.to_string(),
        value: value.to_string(),
    }
}

pub fn headers(list: &[(&str, &str)]) -> HashSet<HttpHeader> {
    list.iter().map(|(key, value)| header(key, value)).collect()
}

pub fn request(
    method: HttpMethod,
    path: &str,
    headers: HashSet<HttpHeader>,
    body: Option<ParsedRequestBody>,
) -> HttpRequest {
    HttpRequest::new(
        method,
        ParsedPath::new(path.to_string(), Vec::new(), false),
        Vec::new(),
        "1.1".to_string(),
        headers,
        body,
    )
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
