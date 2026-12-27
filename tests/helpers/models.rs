#![allow(dead_code)]

use relay_web_server::http::enums::{HttpMethod, HttpStatus};
use relay_web_server::http::models::{
    ByteRange, ExtractedRange, HttpHeader, HttpRequest, HttpResponse, ParsedPath, ParsedRequestBody,
};
use std::collections::HashSet;
use std::path::Path;
use tempfile::NamedTempFile;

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

pub fn has_header(response: &HttpResponse, header_name: &str) -> bool {
    response.headers.iter().any(|h| h.key == header_name)
}

pub fn get_header_value(response: &HttpResponse, header_name: &str) -> Option<String> {
    response
        .headers
        .iter()
        .find(|h| h.key == header_name)
        .map(|h| h.value.clone())
}

pub fn create_byte_range(start: Option<u64>, end: Option<u64>) -> ByteRange {
    ByteRange { start, end }
}

pub fn create_extracted_range(start: u64, end: u64, data: &[u8]) -> ExtractedRange {
    ExtractedRange {
        start,
        end,
        data: data.to_vec(),
    }
}

pub fn assert_response_headers(
    response: &HttpResponse,
    status: HttpStatus,
    expected_headers: &[&str],
) {
    assert_eq!(response.status, status);
    for header in expected_headers {
        assert!(has_header(response, header), "Expected header: {}", header);
    }
}

pub fn create_temp_static_file(content: &[u8]) -> (NamedTempFile, String) {
    let static_files_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("webroot")
        .join("static_files");

    let file = NamedTempFile::new_in(&static_files_dir).unwrap();
    std::fs::write(file.path(), content).unwrap();

    let uri = format!(
        "static_files/{}",
        file.path().file_name().unwrap().to_string_lossy()
    );

    (file, uri)
}
