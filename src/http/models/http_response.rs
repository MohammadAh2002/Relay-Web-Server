use crate::http::models::http_header::HttpHeader;
use std::collections::HashSet;
use crate::http::enums::status_code::HttpStatus;

pub struct HttpResponse {
    pub status: HttpStatus,
    pub headers: HashSet<HttpHeader>,
    pub body: Option<Vec<u8>>,
}

impl HttpResponse {
    pub fn new() -> Self {
        Self {
            status: HttpStatus::Default,
            headers: HashSet::new(),
            body: None,
        }
    }
}
