use crate::http::enums::HttpStatus;
use crate::http::models::HttpHeader;
use std::collections::HashSet;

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
