use crate::helpers::{header, response};
use relay_web_server::http::enums::status_code::HttpStatus;
use relay_web_server::http::response_builder;
use std::collections::HashSet;

#[cfg(test)]
mod tests_build_respone_function {
    use super::*;

    #[test]
    fn test_success_build_respone() {
        let mut headers = HashSet::new();
        headers.insert(header("Content-Type", "text/plain"));

        let response = response(HttpStatus::Ok, headers, Some(b"hello".to_vec()));

        let result = response_builder::build_respone(response);

        assert!(result.is_ok());

        let bytes = result.ok().unwrap();
        let raw = String::from_utf8_lossy(&bytes).to_string();

        assert!(raw.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(raw.contains("Content-Type: text/plain\r\n"));
        assert!(raw.contains("\r\n\r\nhello"));
    }

    #[test]
    fn test_success_build_respone_without_body() {
        let response = response(HttpStatus::Ok, HashSet::new(), None);

        let result = response_builder::build_respone(response);

        assert!(result.is_ok());

        let raw = String::from_utf8_lossy(&result.ok().unwrap()).to_string();
        assert!(raw.ends_with("\r\n\r\n"));
    }

    #[test]
    fn test_fail_build_respone_with_invalid_header() {
        let mut headers = HashSet::new();
        // header value with CR/LF fails validation inside build_headers
        headers.insert(header("X-Bad", "line1\r\nline2"));

        let response = response(HttpStatus::Ok, headers, None);

        let result = response_builder::build_respone(response);

        assert!(result.is_err());
    }
}

