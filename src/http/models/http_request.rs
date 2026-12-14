use std::collections::HashSet;

use crate::http::enums::HttpMethod;
use crate::http::models::{HttpHeader, ParsedPath, ParsedRequestBody, QueryParameter};

#[derive(Debug)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: ParsedPath,
    pub version: String,
    pub headers: HashSet<HttpHeader>,
    pub body: Option<ParsedRequestBody>,
    pub query_parameters: Vec<QueryParameter>,
}

impl HttpRequest {
    pub fn new(
        method: HttpMethod,
        path: ParsedPath,
        query_parameters: Vec<QueryParameter>,
        version: String,
        headers: HashSet<HttpHeader>,
        body: Option<ParsedRequestBody>,
    ) -> Self {
        Self {
            method,
            path,
            query_parameters,
            version,
            headers,
            body,
        }
    }
}
