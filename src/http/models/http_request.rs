use crate::http::enums::methods::HttpMethod;
use crate::http::models::http_header::HttpHeader;
use crate::http::models::parsed_request_body::ParsedRequestBody;
use crate::http::models::parsed_path::ParsedPath;
use std::collections::HashSet;
use crate::http::models::query_parameter::QueryParameter;

#[derive(Debug)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: ParsedPath,
    pub version: String,
    pub headers: HashSet<HttpHeader>,
    pub body: Option<ParsedRequestBody>,
    pub queryparameter: Vec<QueryParameter>
}

impl HttpRequest {
    pub fn new(
        method: HttpMethod,
        path: ParsedPath,
        queryparameter: Vec<QueryParameter>,
        version: String,
        headers: HashSet<HttpHeader>,
        body: Option<ParsedRequestBody>
    ) -> Self {
        Self {
            method: method,
            path: path,
            queryparameter: queryparameter,
            version: version,
            headers: headers,
            body: body
            
        }
    }
}
